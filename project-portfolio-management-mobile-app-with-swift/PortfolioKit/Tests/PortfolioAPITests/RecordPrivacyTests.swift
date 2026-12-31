// MA-8.8: the real HTTP transport uses an ephemeral URLSessionConfiguration with no URL cache and cookies off.

import Foundation
import PortfolioAPI
import Testing

@Suite struct RecordPrivacyTests {
    @Test func urlSessionTransportUsesEphemeralSessionWithoutCacheOrCookies() {
        let transport = URLSessionTransport()
        let config = transport.sessionConfiguration
        #expect(config.urlCache == nil)
        #expect(config.httpCookieAcceptPolicy == .never)
        #expect(config.httpShouldSetCookies == false)
        // Ephemeral sessions never share the persistent cookie or credential storages.
        #expect(config.httpCookieStorage !== HTTPCookieStorage.shared)
        #expect(config.urlCredentialStorage !== URLCredentialStorage.shared)
    }
}
