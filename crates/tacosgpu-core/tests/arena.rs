//! M09 and M10 use the independent small model of the session tests.
#[path = "support/session_record.rs"]
#[allow(dead_code, unused_imports)]
mod support;
use support::ModelFile;
use tacosgpu_core::{
    Error, GenerationStep, Gguf, GgufLimits, Greedy, KvStorage, ModelWeights, Projection,
    ProjectionKind, Q1Matrix, SessionLayout,
};

fn small(run: impl FnOnce(ModelWeights<'_, '_>)) {
    let file = ModelFile::small().bytes();
    let mut places = [0; 64];
    let gguf = Gguf::parse(&file, &GgufLimits::default(), &mut places).unwrap();
    run(ModelWeights::read(&gguf).unwrap());
}

#[test]
fn bdd_m09_arena() {
    small(|weights| {
        let config = weights.configuration();
        for n in [0, config.shape().trained_context + 1, usize::MAX] {
            assert!(SessionLayout::new(&config, n).is_err());
        }
        for n in [1, 512, 2048] {
            let layout = SessionLayout::new(&config, n).unwrap();
            let lengths = [512 * n, 256, 2688 + n, 5];
            let total = lengths.iter().sum::<usize>();
            assert_eq!(layout.values(), total);
            assert_eq!(layout.bytes(), total * 4);
            let mut slab = vec![-1.; total + 2];
            assert_eq!(layout.split(&mut slab[..total - 1]).err(), Some(Error::InvalidLength));
            let rows = layout.split(&mut slab[1..]).unwrap();
            let mut offset = 1;
            for (i, row) in [rows.cache, rows.state, rows.work, rows.scores].into_iter().enumerate()
            {
                assert_eq!(row.len(), lengths[i]);
                row.fill(i as f32);
            }
            for (i, len) in lengths.into_iter().enumerate() {
                assert!(slab[offset..offset + len].iter().all(|&x| x == i as f32));
                offset += len;
            }
            assert_eq!((slab[0], slab[offset]), (-1., -1.));
        }
        // A cache kept in another format has its own rows: the others are the same.
        let kept = config.kv_layout(KvStorage::F16, 512).unwrap();
        let layout = SessionLayout::beside(&config, &kept).unwrap();
        let mut slab = vec![0.; layout.values()];
        let rows = layout.split(&mut slab).unwrap();
        let lengths = [rows.cache, rows.state, rows.work, rows.scores].map(|row| row.len());
        assert_eq!(lengths, [0, 256, 2688 + 512, 5]);
    })
}

struct Count(usize);
impl<'a> Projection<'a> for Count {
    fn project(
        &mut self,
        _: ProjectionKind,
        m: Q1Matrix<'a>,
        x: &[f32],
        y: &mut [f32],
    ) -> Result<(), Error> {
        self.0 += 1;
        m.gemv_f32(x, y)
    }
}

#[test]
fn bdd_m10_cancel() {
    small(|weights| {
        let layout = SessionLayout::new(&weights.configuration(), 6).unwrap();
        let mut slab = vec![f32::NAN; layout.values()];
        let mut count = Count(0);
        let mut polls = 0;
        let r = layout.split(&mut slab).unwrap();
        let err = Greedy::new_interruptible(
            &weights,
            &[4, 0, 2],
            1,
            3,
            (r.cache, r.state, r.work),
            &mut count,
            || {
                polls += 1;
                polls == 2
            },
        )
        .err();
        assert_eq!(err, Some(Error::Cancelled));
        assert_eq!(count.0, 2 * 7);
        let r = layout.split(&mut slab).unwrap();
        let mut s =
            Greedy::new_with(&weights, &[4, 0, 2], 1, 3, (r.cache, r.state, r.work), &mut count)
                .unwrap();
        assert_eq!(s.step_with(r.work, r.scores, &mut count), Ok(GenerationStep::Token(0)));
        let before = count.0;
        assert_eq!(
            s.step_interruptible(r.work, r.scores, &mut count, || true),
            Err(Error::Cancelled)
        );
        assert_eq!(s.step_with(r.work, r.scores, &mut count), Err(Error::Cancelled));
        assert_eq!((count.0, s.cache().tokens()), (before, 4));
        let r = layout.split(&mut slab).unwrap();
        let mut fresh = Greedy::new(&weights, &[1], 1, 2, r.cache, r.state, r.work).unwrap();
        assert_eq!(fresh.cache().tokens(), 1);
        for id in [2, 3] {
            assert_eq!(fresh.step(r.work, r.scores), Ok(GenerationStep::Token(id)));
        }
        assert_eq!(
            fresh.step_interruptible(r.work, r.scores, &mut count, || true),
            Ok(GenerationStep::Limit)
        );
    })
}
