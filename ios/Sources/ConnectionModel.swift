import Foundation

@MainActor
final class ConnectionModel: ObservableObject {
    @Published var version: ServerVersion?
    @Published var agents: [AgentProfile] = []
    @Published var busy = false
    @Published var error: String?
    @Published var checkedAt: Date?
    @Published var account: OIDCAccount?
    @Published var pendingRemoteRevocation = false

    private let client = ServerClient()
    private let auth = AuthCoordinator.shared

    var isSignedIn: Bool {
        account != nil || auth.isSignedIn
    }

    func start() async {
        auth.purgeLegacyBearerIfPresent()
        account = auth.account
        pendingRemoteRevocation = auth.pendingRemoteRevocation
        guard auth.isSignedIn else { return }
        await refresh()
    }

    func signIn() async {
        guard !busy else { return }
        busy = true
        error = nil
        defer { busy = false }
        do {
            try await auth.signIn()
            account = auth.account
            pendingRemoteRevocation = auth.pendingRemoteRevocation
        } catch {
            if let localized = error as? LocalizedError, let desc = localized.errorDescription {
                self.error = desc
            } else {
                let ns = error as NSError
                self.error = "Sign-in failed (\(ns.domain) \(ns.code)): \(ns.localizedDescription)"
            }
            return
        }
        busy = false
        await refresh()
    }

    func refresh() async {
        guard !busy else { return }
        busy = true
        error = nil
        version = nil
        agents = []
        checkedAt = nil
        defer { busy = false }
        do {
            let token = try await auth.validAccessToken()
            let info: ServerVersion = try await client.get("api/version", token: token)
            let catalog: [AgentProfile] = try await client.get("api/agent", token: token)
            version = info
            agents = catalog.filter { !$0.hidden }
            checkedAt = Date()
            account = auth.account
            VerificationReceipt.write(version: info.version, agentCount: agents.count)
        } catch let failure as ClientError {
            error = failure.localizedDescription
            account = auth.account
        } catch {
            self.error = "Cannot reach the server. Check your connection and try again."
        }
    }

    func disconnect() async {
        await auth.signOut()
        account = nil
        pendingRemoteRevocation = auth.pendingRemoteRevocation
        version = nil
        agents = []
        checkedAt = nil
        error = nil
    }
}
