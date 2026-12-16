import SwiftUI

struct SettingsView: View {
    @ObservedObject var model: ConnectionModel
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        NavigationStack {
            Form {
                Section("Server") {
                    LabeledContent("API", value: ServerClient.origin.absoluteString)
                        .font(.footnote)
                    LabeledContent("Identity", value: OIDCConfig.issuer)
                        .font(.footnote)
                }

                Section {
                    if let account = model.account {
                        LabeledContent("User", value: account.username ?? account.email ?? account.subject)
                        if let email = account.email {
                            LabeledContent("Email", value: email)
                        }
                        LabeledContent("Device Key", value: String(account.keyThumbprint.prefix(12)) + "…")
                            .font(.footnote.monospaced())
                        Button("Refresh connection") {
                            Task { await model.refresh() }
                        }
                        .disabled(model.busy)
                    } else {
                        Button {
                            Task {
                                await model.signIn()
                                if model.account != nil { dismiss() }
                            }
                        } label: {
                            HStack {
                                Image(systemName: "person.badge.key.fill")
                                Text(model.busy ? "Signing in…" : "Sign in with Keycloak")
                            }
                        }
                        .disabled(model.busy)
                    }
                } header: {
                    Text("Zero-Trust Authentication")
                } footer: {
                    Text("Authenticates with Keycloak (PKCE S256) and binds tokens to a non-exportable Secure Enclave device key (RFC 9449 DPoP). No static bearer token is stored.")
                }

                if let error = model.error {
                    Text(error).foregroundStyle(.red)
                }

                if model.pendingRemoteRevocation {
                    Text("Signed out locally. Remote session revocation will complete when online.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }

                if model.isSignedIn {
                    Button("Sign out", role: .destructive) {
                        Task {
                            await model.disconnect()
                            dismiss()
                        }
                    }
                }
            }
            .navigationTitle("Settings")
            .toolbar { Button("Done") { dismiss() } }
        }
    }
}
