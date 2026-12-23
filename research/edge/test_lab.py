"""Small independent checks. No checkpoint, compiler or network required."""
import unittest
import numpy as np

import analyze as report
import attention as stress
import model_probe as probe


class EdgeMath(unittest.TestCase):
    def test_sign_layout(self):
        blob = bytearray([0x00, 0x38, 0x81, 0x01] + [0]*13 + [0x80])
        x = probe.expand(blob, 0, 1, 128)
        expected = np.full((1, 128), -0.5)
        expected[0, [0, 7, 8, 127]] = 0.5
        np.testing.assert_array_equal(x, expected)

    def test_scale_and_prefix(self):
        rng = np.random.default_rng(128)
        x = rng.normal(size=(len(probe.MODES), 1, 1, 15, 128)).astype('f')
        x[:, 0, 0, 10] = 0.
        y = probe.cache(x, True)
        np.testing.assert_array_equal(y[0], x[0])
        np.testing.assert_array_equal(y[3, ..., :8, :], x[3, ..., :8, :].astype('e'))
        np.testing.assert_array_equal(y[3, ..., 8:, :], probe.qdq(x[3, ..., 8:, :], 8))
        np.testing.assert_array_equal(y[:, 0, 0, 10], 0.)

    def test_grouped_causal(self):
        rng = np.random.default_rng(512)
        q, k, v = [rng.normal(size=(1, 1, n, 9, 128)).astype('f') for n in (16,8,8)]
        full = probe.attention(q, k, v)[0, 0].reshape(9, 16, 128)
        for t in (0, 3, 8):
            for h in range(16):
                idx = (0, 0, h//2, slice(0, t+1))
                ref, _ = stress.dense(q[0, 0, h, t:t+1], k[idx], v[idx])
                np.testing.assert_allclose(full[t, h], ref[0], atol=2e-6)

    def test_stable_online(self):
        q, k, v = stress.samples("normal", 129, 1)
        ref, _ = stress.dense(q, k, v)
        for tile in (1, 31, 32, 128, 256):
            np.testing.assert_allclose(stress.online(q, k, v, tile), ref, atol=2e-6)

    def test_saturated_scores(self):
        q, k, v = stress.samples("normal", 129, 1)
        k[-1] = q[0]*1000.
        gold = (q.astype('d') @ k.astype('d').T) / np.sqrt(128.)
        ref, _ = stress.dense(q, k, v)
        for tile in (1, 31, 32, 128, 256):
            # Isolate F32 dot rounding from errors in online softmax.
            scores = np.concatenate([
                (q @ k[i:i+tile].T)*np.float32(128.**-.5)
                for i in range(0, len(k), tile)
            ], axis=1).astype('d')
            p = np.exp(scores - scores.max(-1, keepdims=True))
            result = stress.online(q, k, v, tile)
            np.testing.assert_allclose(result, (p/p.sum(-1, keepdims=True)) @ v, atol=2e-6)
            # Each softmax row has a conservative l_inf to l_1 Lipschitz bound of 2.
            bound = 2*np.abs(scores-gold).max(-1)*np.abs(v).max() + 2e-6
            self.assertTrue((np.abs(result-ref).max(-1) <= bound).all())
            self.assertTrue(np.isfinite(result).all())

    def test_channel_tail(self):
        _, k, v = stress.samples("normal", 65, 1)
        a, b = stress.policy(k, v, 'channel4')
        a0, b0 = stress.policy(k, v, 'token4')
        np.testing.assert_array_equal(b0, b)
        self.assertFalse(np.array_equal(a0[:-1], a[:-1]))
        np.testing.assert_array_equal(a[-1], k[-1].astype('e'))
        np.testing.assert_array_equal(b[-1], v[-1].astype('e'))
        k2 = k.copy()
        k2[:, 7] = 99
        a2, _ = stress.policy(k2, v, 'channel4')
        np.testing.assert_array_equal(a[:, 8], a2[:, 8])

    def test_log_partition(self):
        logits = np.random.default_rng(42).standard_normal((4,2,11,2050)).astype('f')*10
        logits[..., -1] += 18
        gold = logits.astype('d')
        logp = gold - np.log(np.exp(gold).sum(-1, keepdims=True))
        ref = (np.exp(logp[0])*(logp[0]-logp)).sum(-1)
        top, kl = probe.metrics([logits[..., :1], logits[..., 1:2048], logits[..., 2048:]])
        np.testing.assert_allclose(kl, ref, rtol=0., atol=2e-12)
        np.testing.assert_array_equal(top, logits.argmax(-1))

    def test_memory(self):
        self.assertEqual(report.WEIGHTS+5945120, 248302272)
        for n in (0, 1, 8, 512, 4096):
            expected = 28*8*128*2*(min(8,n)*2 + max(0,n-8)*34/32)
            self.assertEqual(report.cache_bytes('kv8_first8',n), expected)
        self.assertEqual(report.cache_bytes('kv16',512), 56*2**20)

    def test_precision_search(self):
        old = probe.MODES
        self.addCleanup(setattr, probe, 'MODES', old)
        probe.MODES = probe.REFINE_MODES
        rng = np.random.default_rng(42)
        x = rng.standard_normal((8, 2, 8, 20, 128)).astype('f')
        for key in (False, True):
            y = probe.cache(x, key)
            for i, group in enumerate([32, 16, 8, 4], 2):
                np.testing.assert_array_equal(y[i], probe.qdq(x[i], 8, group=group))
            j = 6 if key else 7
            np.testing.assert_array_equal(y[j], x[j].astype('e'))
            np.testing.assert_array_equal(y[13-j], probe.qdq(x[13-j], 8))
        choices = dict(kv8=(.984, .001), kv8_g16=(.999, .003), kv8_g8=(.985, .002),
                       k8v16=(1., .0001), kv16=(1., 0.))
        self.assertEqual(report.select(choices), 'kv8_g8')
        self.assertEqual(report.cache_bytes('kv8_g8', 512), 35*2**20)

    def test_reordering_overflow_counterexample(self):
        # Finite scalar output with scale zero, overflow for an unscaled table.
        x = np.full(8, np.finfo('f').max, dtype='f')
        with np.errstate(over='ignore', invalid='ignore'):
            self.assertEqual(np.sum(x*0), 0)
            self.assertFalse(np.isfinite(np.sum(x)*0))


if __name__ == '__main__':
    unittest.main()
