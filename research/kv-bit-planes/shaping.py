"""Transformations de shaping pour quantification vectorielle."""

import numpy as np

def _hadamard(n):
    """Matrice de Walsh-Hadamard normalisée ; pour trois fois une puissance de 2, suivie d'un mélange orthogonal de 3 valeurs."""
    h, size = np.array([[1.0]]), n // 3 if n % 3 == 0 else n
    while h.shape[0] < size:
        h = np.kron(h, np.array([[1.0, 1.0], [1.0, -1.0]]))
    if size != n:
        h = np.kron(h, np.array([[2.0, 2.0, 2.0], [6 ** 0.5, 0.0, -(6 ** 0.5)], [2 ** 0.5, -2 * 2 ** 0.5, 2 ** 0.5]]) / 2)
    if h.shape[0] != n:
        raise ValueError("d doit être une puissance de 2")
    return h / np.sqrt(float(n))

def _as64(a):
    """Conversion en float64."""
    return np.asarray(a, dtype=np.float64)

def identity(cx, cq):
    """Transformation identité."""
    cx64 = _as64(cx)
    _ = _as64(cq)
    d = cx64.shape[0]
    ident = np.eye(d, dtype=np.float64)
    return ident.astype(np.float32), ident.copy().astype(np.float32)

def diagonal(cx, cq):
    """Transformation diagonale optimale."""
    cx64 = _as64(cx)
    cq64 = _as64(cq)
    a = np.diag(cx64)
    b = np.diag(cq64)
    t = (b / a) ** 0.25
    t *= np.exp(-np.mean(np.log(t)))
    tmat = np.diag(t)
    tinv = np.diag(1.0 / t)
    return tmat.astype(np.float32), tinv.astype(np.float32)

def wush(cx, cq, gamma=1e-2):
    """Transformation de Wush."""
    cx64 = _as64(cx)
    cq64 = _as64(cq)
    cx64 = 0.5 * (cx64 + cx64.T)
    cq64 = 0.5 * (cq64 + cq64.T)
    d = cx64.shape[0]
    ident = np.eye(d, dtype=np.float64)
    a = gamma * np.trace(cq64) / d
    b = gamma * np.trace(cx64) / d
    cqg = cq64 + a * ident
    cxg = cx64 + b * ident
    L = np.linalg.cholesky(cqg)
    A = L.T @ cxg @ L
    A = 0.5 * (A + A.T)
    lam, U = np.linalg.eigh(A)
    if np.min(lam) <= 0.0:
        raise np.linalg.LinAlgError("matrice non définie positive")
    H = _hadamard(d)
    p = lam ** (-0.25)
    q = lam ** 0.25
    T = (H * p) @ U.T @ L.T
    Tinv = np.linalg.solve(L.T, (U * q) @ H.T)
    return T.astype(np.float32), Tinv.astype(np.float32)

def cost(t, tinv, cx, cq):
    """Coût attendu normalisé."""
    t64 = _as64(t)
    tinv64 = _as64(tinv)
    cx64 = _as64(cx)
    cq64 = _as64(cq)
    m1 = t64 @ cx64 @ t64.T
    m2 = tinv64.T @ cq64 @ tinv64
    num = np.trace(m1) * np.trace(m2)
    den = np.trace(cx64) * np.trace(cq64)
    return float(num / den)

def _random_orthogonal(d, rng):
    """Base orthogonale aléatoire."""
    q, r = np.linalg.qr(rng.standard_normal((d, d)))
    q *= np.where(np.diag(r) < 0.0, -1.0, 1.0)
    return q

if __name__ == "__main__":
    rng = np.random.default_rng(123)
    d = 128
    eig = 1.0 / (np.arange(1, d + 1, dtype=np.float64) ** 2)
    for _ in range(3):
        qx = _random_orthogonal(d, rng)
        qq = _random_orthogonal(d, rng)
        cx = qx @ np.diag(eig) @ qx.T
        cq = qq @ np.diag(eig) @ qq.T
        cx = 0.5 * (cx + cx.T)
        cq = 0.5 * (cq + cq.T)
        tid, tiid = identity(cx, cq)
        td, tidg = diagonal(cx, cq)
        tw, tiw = wush(cx, cq, gamma=1e-6)
        for tm, tim in ((tid, tiid), (td, tidg), (tw, tiw)):
            prod = tm.astype(np.float64) @ tim.astype(np.float64)
            assert np.max(np.abs(prod - np.eye(d))) < 1e-3
        cw = cost(tw, tiw, cx, cq)
        cd = cost(td, tidg, cx, cq)
        assert cw <= cd + 1e-12
        assert cd <= 1.0 + 1e-9
        gamma = 1e-6
        ident = np.eye(d, dtype=np.float64)
        a = gamma * np.trace(cq) / d
        b = gamma * np.trace(cx) / d
        L = np.linalg.cholesky(cq + a * ident)
        A = L.T @ (cx + b * ident) @ L
        lam = np.linalg.eigvalsh(0.5 * (A + A.T))
        expected = (np.sum(np.sqrt(lam)) ** 2) / (np.trace(cx) * np.trace(cq))
        assert abs(cw - expected) <= 0.01 * abs(expected)
        tw64 = tw.astype(np.float64)
        dvec = np.diag(tw64 @ cx @ tw64.T)
        assert np.all(np.abs(dvec - np.mean(dvec)) <= 0.01 * np.mean(dvec))
