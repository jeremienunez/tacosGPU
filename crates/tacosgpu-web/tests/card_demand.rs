//! What the card of a browser is told, written as JSON: every figure, every name, every text.
use tacosgpu_gpu::{
    Access, BufferId, Constant, Entry, Feature, Given, Limit, Order, Pipeline, Shader, Slot, Span,
    User, Wanted,
};
use tacosgpu_web::card::demand::{buffers, calls, kernels, opening};

fn kernel(name: &str, text: &'static str, constants: Vec<(&'static str, Constant)>) -> Pipeline {
    Pipeline {
        name: name.to_owned(),
        entry: Entry { shader: Shader { file: "sum", text }, name: "project" },
        lanes: 16,
        memory: 0,
        slots: vec![
            Slot { binding: 0, access: Access::Read },
            Slot { binding: 3, access: Access::Write },
        ],
        constants,
    }
}

#[test]
fn a_card_is_opened_with_the_limits_and_the_functions_of_the_plan() {
    // A count of bytes past 32 bits is written whole.
    let limits = [(Limit::BufferSize, 5_993_834_848), (Limit::Bindings, 10)];
    assert_eq!(
        opening(&limits, &[Feature::Timestamps]),
        r#"{"limits":{"maxBufferSize":5993834848,"maxStorageBuffersPerShaderStage":10},"features":["timestamp-query"]}"#
    );
    assert_eq!(opening(&[], &[]), r#"{"limits":{},"features":[]}"#);
}

#[test]
fn a_buffer_says_its_length_and_who_reads_it() {
    let one = Wanted { bytes: 4_294_967_300, user: User::Kernels };
    let other = Wanted { bytes: 68, user: User::Host };
    assert_eq!(buffers(&[one, other]), "[[4294967300,false],[68,true]]");
    assert_eq!(buffers(&[]), "[]");
}

#[test]
fn a_text_is_given_once_and_every_sign_of_it_comes_through() {
    let first = kernel("one", "// \"a\" \\ b\u{1}é\n", vec![("WIDTH", Constant::Count(2048))]);
    let second = kernel("two", first.entry.shader.text, vec![("EPSILON", Constant::Float(0.5))]);
    let third = kernel("three", "other", vec![]);
    let written = kernels(&[first, second, third]);
    let texts = r#"{"texts":["// \"a\" \\ b\u0001é\u000a","other\u000a"],"kernels":["#;
    assert!(written.starts_with(texts), "{written}");
    let slots = r#""slots":[[0,false],[3,true]]"#;
    for one in [
        format!(
            r#"{{"name":"one","text":0,"entry":"project","constants":{{"WIDTH":2048}},{slots}}}"#
        ),
        format!(
            r#"{{"name":"two","text":0,"entry":"project","constants":{{"EPSILON":0.5}},{slots}}}"#
        ),
        format!(r#"{{"name":"three","text":1,"entry":"project","constants":{{}},{slots}}}"#),
    ] {
        assert!(written.contains(&one), "{one} in {written}");
    }
}

#[test]
fn a_float_constant_keeps_every_bit() {
    for value in [1e-30_f32, 1.0 / 127.0, 3.402_823_5e38, 1e-45] {
        let written = kernels(&[kernel("one", "", vec![("VALUE", Constant::Float(value))])]);
        let from = written.split_once("\"VALUE\":").expect("its name").1;
        let digits = from.split_once('}').expect("its end").0;
        // A page reads every number as a float of 64 bits, and gives it to the shader as one of 32.
        assert_eq!((digits.parse::<f64>().expect("a number") as f32).to_bits(), value.to_bits());
    }
}

#[test]
fn a_call_says_its_kernel_its_groups_and_what_each_binding_sees() {
    let span = |buffer, start, bytes| Span { buffer: BufferId(buffer), start, bytes };
    let given = vec![
        Given { binding: 0, span: span(7, 256, 64) },
        Given { binding: 3, span: span(9, 0, 4_294_967_300) },
    ];
    let order = Order { kernel: 2, groups: [65_535, 3], given };
    let alone = Order { kernel: 0, groups: [1, 1], given: vec![] };
    assert_eq!(
        calls(&[order, alone]),
        "[[2,[65535,3],[[0,7,256,64],[3,9,0,4294967300]]],[0,[1,1],[]]]"
    );
}
