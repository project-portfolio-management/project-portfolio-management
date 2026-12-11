// MA-8.3: the server settings a device-management service supplies (iOS managed app configuration, the dictionary
// under `com.apple.configuration.managed` in user defaults). A value supplied wins over what the person saved and
// cannot be edited; one not supplied stays the person's. Read once, when the app starts: a configuration changed while
// the app runs is taken up at the next launch. The app runs the same on a device that is not managed.

import Foundation
import PortfolioAPI
import PortfolioAuth

/// The server screen's four fields as text, before they are checked.
public struct ServerEntry: Sendable, Hashable {
    public var serviceURL: String
    public var issuer: String
    public var clientID: String
    public var redirectURI: String

    public init(serviceURL: String = "", issuer: String = "", clientID: String = "", redirectURI: String = OIDCSettings.defaultRedirectURI) {
        self.serviceURL = serviceURL
        self.issuer = issuer
        self.clientID = clientID
        self.redirectURI = redirectURI
    }

    /// The fields as stored settings show them; empty when there are none.
    public init(_ settings: ServerSettings?) {
        self.init(
            serviceURL: settings?.serviceURL.absoluteString ?? "",
            issuer: settings?.oidc?.issuer ?? "",
            clientID: settings?.oidc?.clientID ?? "",
            redirectURI: settings?.oidc?.redirectURI ?? OIDCSettings.defaultRedirectURI)
    }

    /// The settings these fields make, or nil with the problems by field (`serviceURL`, `issuer`, `clientID`,
    /// `redirectURI`).
    public func validated() -> (settings: ServerSettings?, errors: [String: String]) {
        var found: [String: String] = [:]
        var service: URL?
        switch ServerAddress.parse(serviceURL) {
        case .success(let url): service = url
        case .failure(.notAURL): found["serviceURL"] = Copy.serverErrorNotAURL.text
        case .failure(.needsHTTPS): found["serviceURL"] = Copy.serverErrorNeedsHTTPS.text
        }
        let issuerText = issuer.trimmingCharacters(in: .whitespacesAndNewlines)
        var oidc: OIDCSettings?
        if issuerText.isEmpty {
            if let service, !ServerAddress.isDevelopment(service) {
                found["issuer"] = Copy.serverErrorIssuerRequired.text
            }
        } else {
            switch ServerAddress.parse(issuerText) {
            case .success: break
            case .failure(.notAURL): found["issuer"] = Copy.serverErrorNotAURL.text
            case .failure(.needsHTTPS): found["issuer"] = Copy.serverErrorNeedsHTTPS.text
            }
            let client = clientID.trimmingCharacters(in: .whitespacesAndNewlines)
            if client.isEmpty { found["clientID"] = Copy.serverErrorClientID.text }
            let redirect = redirectURI.trimmingCharacters(in: .whitespacesAndNewlines)
            let expectedScheme = URL(string: OIDCSettings.defaultRedirectURI)?.scheme?.lowercased()
            if URL(string: redirect)?.scheme?.lowercased() != expectedScheme {
                found["redirectURI"] = Copy.serverErrorRedirectURI.text
            }
            oidc = OIDCSettings(issuer: issuerText, clientID: client, redirectURI: redirect)
        }
        guard found.isEmpty, let service else { return (nil, found) }
        return (ServerSettings(serviceURL: service, oidc: oidc), found)
    }
}

/// The values a device-management service supplies; nil where it supplies none.
public struct ManagedSettings: Sendable, Hashable {
    /// The user-defaults key under which iOS puts an app's managed configuration.
    public static let configurationKey = "com.apple.configuration.managed"
    public static let serviceURLKey = "service_url"
    public static let issuerKey = "issuer"
    public static let clientIDKey = "client_id"
    public static let redirectURIKey = "redirect_uri"

    public var serviceURL: String?
    public var issuer: String?
    public var clientID: String?
    public var redirectURI: String?

    public init(serviceURL: String? = nil, issuer: String? = nil, clientID: String? = nil, redirectURI: String? = nil) {
        self.serviceURL = serviceURL
        self.issuer = issuer
        self.clientID = clientID
        self.redirectURI = redirectURI
    }

    /// Reads the four keys of a managed configuration. A missing, blank or non-text value is not supplied.
    public init(configuration: [String: Any]?) {
        func read(_ key: String) -> String? {
            guard let text = (configuration?[key] as? String)?.trimmingCharacters(in: .whitespacesAndNewlines),
                !text.isEmpty
            else { return nil }
            return text
        }
        self.init(
            serviceURL: read(Self.serviceURLKey), issuer: read(Self.issuerKey), clientID: read(Self.clientIDKey),
            redirectURI: read(Self.redirectURIKey))
    }

    /// What this device's management service supplies for the app; empty on a device that is not managed.
    public static func ofDevice(defaults: UserDefaults = .standard) -> ManagedSettings {
        ManagedSettings(configuration: defaults.dictionary(forKey: configurationKey))
    }

    public var isEmpty: Bool { self == ManagedSettings() }

    /// Whether the field (`serviceURL`, `issuer`, `clientID`, `redirectURI`) is supplied, and so locked.
    public func locks(_ field: String) -> Bool {
        switch field {
        case "serviceURL": serviceURL != nil
        case "issuer": issuer != nil
        case "clientID": clientID != nil
        case "redirectURI": redirectURI != nil
        default: false
        }
    }

    /// `entry` with every supplied value put over it.
    public func fill(_ entry: ServerEntry) -> ServerEntry {
        ServerEntry(
            serviceURL: serviceURL ?? entry.serviceURL, issuer: issuer ?? entry.issuer,
            clientID: clientID ?? entry.clientID, redirectURI: redirectURI ?? entry.redirectURI)
    }

    /// The settings the app starts with: the stored ones with the supplied values over them. Nil when there is
    /// nothing to use yet, or when the result breaks the app's own rules (an address that is not HTTPS, say): the
    /// server screen then shows the supplied values, locked, and says what is wrong. A managed value never makes the
    /// app use an address it would refuse from a person.
    public func over(_ stored: ServerSettings?) -> ServerSettings? {
        guard !isEmpty else { return stored }
        guard var effective = fill(ServerEntry(stored)).validated().settings else { return nil }
        // Nothing the session depends on changed: keep what else was stored with it.
        if let stored, stored.serviceURL == effective.serviceURL, stored.oidc == effective.oidc {
            effective.withoutSignIn = stored.withoutSignIn
        }
        return effective
    }
}
