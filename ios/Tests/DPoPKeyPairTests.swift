import XCTest
@testable import CodeTether

final class DPoPKeyPairTests: XCTestCase {
    func testSecureEnclaveKeyAndProofGeneration() throws {
        DPoPKeyPair.deletePrivateKey()
        let key = try DPoPKeyPair.loadOrCreatePrivateKey()
        let jwk = try DPoPKeyPair.publicJWK(from: key)
        XCTAssertEqual(jwk.kty, "EC")
        XCTAssertEqual(jwk.crv, "P-256")
        XCTAssertFalse(jwk.x.isEmpty)
        XCTAssertFalse(jwk.y.isEmpty)

        let thumb = try DPoPKeyPair.thumbprint(from: key)
        XCTAssertEqual(thumb.count, 43)

        let proof = try DPoPKeyPair.makeProof(
            method: "POST",
            url: OIDCConfig.tokenEndpoint,
            accessToken: "sample-token"
        )
        XCTAssertEqual(proof.split(separator: ".").count, 3)
    }
}
