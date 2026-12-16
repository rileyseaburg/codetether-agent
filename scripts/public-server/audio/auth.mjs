import { createHash, createPublicKey, verify as cryptoVerify } from 'node:crypto';

export class HTTPError extends Error {
  constructor(status, message) { super(message); this.name = 'HTTPError'; this.status = status; }
}

const ISSUER = (process.env.CODETETHER_OIDC_ISSUER || 'https://auth.quantum-forge.io/realms/quantum-forge').replace(/\/$/, '');
const JWKS_URI = process.env.CODETETHER_OIDC_JWKS_URI || `${ISSUER}/protocol/openid-connect/certs`;
const AUDIENCE = process.env.CODETETHER_OIDC_AUDIENCE || 'codetether-api';
const ALLOWED_AZP = new Set((process.env.CODETETHER_OIDC_CLIENT_IDS || 'codetether-ios').split(',').map((s) => s.trim()).filter(Boolean));
const EXTERNAL_ORIGIN = (process.env.CODETETHER_PUBLIC_ORIGIN || 'https://server.codetether.run').replace(/\/$/, '');

const jwksState = { keys: [], fetchedAt: 0 };
const replayCache = new Map();

function b64urlToBuf(s) {
  const pad = '='.repeat((4 - (s.length % 4)) % 4);
  return Buffer.from(s.replace(/-/g, '+').replace(/_/g, '/') + pad, 'base64');
}

function b64urlJson(s) {
  return JSON.parse(b64urlToBuf(s).toString('utf8'));
}

function sha256B64url(input) {
  return createHash('sha256').update(input).digest('base64url');
}

function jwkThumbprint(jwk) {
  if (jwk?.kty === 'EC' && jwk.crv && jwk.x && jwk.y) {
    return sha256B64url(JSON.stringify({ crv: jwk.crv, kty: 'EC', x: jwk.x, y: jwk.y }));
  }
  if (jwk?.kty === 'RSA' && jwk.e && jwk.n) {
    return sha256B64url(JSON.stringify({ e: jwk.e, kty: 'RSA', n: jwk.n }));
  }
  throw new HTTPError(401, 'Unsupported DPoP JWK');
}

function verifyJwtSig(jwt, jwk, alg) {
  const parts = jwt.split('.');
  if (parts.length !== 3) throw new HTTPError(401, 'Malformed JWT');
  const signingInput = Buffer.from(`${parts[0]}.${parts[1]}`, 'ascii');
  const sig = b64urlToBuf(parts[2]);
  const key = createPublicKey({ key: jwk, format: 'jwk' });
  const hashAlg = { RS256: 'sha256', RS384: 'sha384', RS512: 'sha512', ES256: 'sha256', ES384: 'sha384', PS256: 'sha256' }[alg];
  if (!hashAlg) throw new HTTPError(401, 'Disallowed JWT algorithm');
  const options = alg.startsWith('ES') ? { dsaEncoding: 'ieee-p1363' } : alg.startsWith('PS') ? { padding: 6 } : undefined;
  const ok = cryptoVerify(hashAlg, signingInput, options ? { key, ...options } : key, sig);
  if (!ok) throw new HTTPError(401, 'Invalid JWT signature');
}

async function getJwk(kid, signal) {
  const now = Date.now();
  const find = () => jwksState.keys.find((k) => k.kid === kid);
  if (now - jwksState.fetchedAt < 300_000) {
    const hit = find();
    if (hit) return hit;
  }
  if (now - jwksState.fetchedAt >= 10_000 || jwksState.keys.length === 0) {
    const res = await fetch(JWKS_URI, { redirect: 'error', signal });
    if (!res.ok) throw new HTTPError(503, 'JWKS unavailable');
    const body = await res.json();
    jwksState.keys = Array.isArray(body.keys) ? body.keys : [];
    jwksState.fetchedAt = Date.now();
  }
  const hit = find();
  if (!hit) throw new HTTPError(401, 'Unknown signing key');
  return hit;
}

function checkReplay(jkt, jti) {
  const now = Date.now();
  if (replayCache.size > 10_000) {
    for (const [k, exp] of replayCache) if (exp <= now) replayCache.delete(k);
  }
  const key = `${jkt}:${jti}`;
  if ((replayCache.get(key) || 0) > now) throw new HTTPError(401, 'Replayed DPoP proof');
  replayCache.set(key, now + 180_000);
}

async function authorizeDpop(accessToken, dpopHeader, method, pathname, signal) {
  if (typeof dpopHeader !== 'string' || !dpopHeader.trim()) {
    throw new HTTPError(401, 'DPoP proof required');
  }
  const proofParts = dpopHeader.trim().split('.');
  if (proofParts.length !== 3) throw new HTTPError(401, 'Malformed DPoP proof');
  const proofHeader = b64urlJson(proofParts[0]);
  const proofClaims = b64urlJson(proofParts[1]);
  if (String(proofHeader.typ || '').toLowerCase() !== 'dpop+jwt') throw new HTTPError(401, 'Invalid DPoP typ');
  if (!proofHeader.jwk || proofHeader.jwk.d) throw new HTTPError(401, 'Invalid DPoP JWK');
  const jkt = jwkThumbprint(proofHeader.jwk);
  verifyJwtSig(dpopHeader.trim(), proofHeader.jwk, proofHeader.alg);

  const expectedHtu = `${EXTERNAL_ORIGIN}${pathname}`;
  const proofHtu = String(proofClaims.htu || '').split('#')[0].split('?')[0];
  if (String(proofClaims.htm || '').toUpperCase() !== method.toUpperCase()) throw new HTTPError(401, 'DPoP htm mismatch');
  if (proofHtu !== expectedHtu) throw new HTTPError(401, 'DPoP htu mismatch');
  const nowSec = Math.floor(Date.now() / 1000);
  if (typeof proofClaims.iat !== 'number' || Math.abs(nowSec - proofClaims.iat) > 120) throw new HTTPError(401, 'DPoP proof expired');
  if (proofClaims.ath !== sha256B64url(accessToken)) throw new HTTPError(401, 'DPoP ath mismatch');
  if (typeof proofClaims.jti !== 'string' || !proofClaims.jti.trim()) throw new HTTPError(401, 'Missing DPoP jti');
  checkReplay(jkt, proofClaims.jti);

  const tokParts = accessToken.split('.');
  if (tokParts.length !== 3) throw new HTTPError(401, 'Malformed access token');
  const tokHeader = b64urlJson(tokParts[0]);
  const tokClaims = b64urlJson(tokParts[1]);
  if (!tokHeader.kid) throw new HTTPError(401, 'Missing token kid');
  const jwk = await getJwk(tokHeader.kid, signal);
  verifyJwtSig(accessToken, jwk, tokHeader.alg);

  if (tokClaims.iss !== ISSUER) throw new HTTPError(401, 'Invalid issuer');
  const aud = Array.isArray(tokClaims.aud) ? tokClaims.aud : [tokClaims.aud];
  if (!aud.includes(AUDIENCE)) throw new HTTPError(401, 'Invalid audience');
  if (!ALLOWED_AZP.has(tokClaims.azp)) throw new HTTPError(401, 'Disallowed client');
  if (typeof tokClaims.exp !== 'number' || tokClaims.exp + 60 < nowSec) throw new HTTPError(401, 'Access token expired');
  if (tokClaims.cnf?.jkt !== jkt) throw new HTTPError(401, 'DPoP key binding mismatch');
}

// Authorize either Keycloak DPoP-bound tokens or legacy static Bearer service tokens.
export async function authorize(header, origin, signal, dpopHeader, method, pathname) {
  if (typeof header === 'string' && /^DPoP \S+$/i.test(header)) {
    const token = header.slice(5).trim();
    await authorizeDpop(token, dpopHeader, method || 'GET', pathname || '/', signal);
    return;
  }
  if (typeof header !== 'string' || !/^Bearer \S+$/.test(header)) {
    throw new HTTPError(401, 'Authentication required');
  }
  const response = await fetch(`${origin}/api/version`, {
    headers: { Authorization: header }, redirect: 'error', signal
  });
  await response.body?.cancel();
  if (!response.ok) throw new HTTPError([401, 403].includes(response.status) ? response.status : 503, 'Authorization unavailable or denied');
}
