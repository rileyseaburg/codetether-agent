import SwiftUI

struct ChatView: View {
    @Environment(\.scenePhase) private var scenePhase
    @ObservedObject var connection: ConnectionModel
    @ObservedObject var chat: ChatModel
    // Internal (not private): ChatView+Toolbar binds these sheets.
    @State var showSettings = false
    @StateObject var voiceInput = VoiceInput()
    @StateObject var voiceOutput = VoiceOutput()
    @State var showHistory = false
    @State private var editingMessage: ChatMessage?

    var body: some View {
        NavigationStack {
            VStack(spacing: 0) {
                Label("CodeTether agent · tools enabled", systemImage: "wrench.and.screwdriver")
                    .font(.caption).padding(8).accessibilityIdentifier("agent-mode")
                if !connection.isSignedIn {
                    VStack(spacing: 8) {
                        Text("Sign in with your Quantum Forge account to connect.")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                        Button {
                            Task {
                                await connection.signIn()
                                if connection.isSignedIn {
                                    await chat.restoreSession()
                                    await chat.loadModels()
                                }
                            }
                        } label: {
                            Label(connection.busy ? "Signing in…" : "Sign in with Keycloak", systemImage: "person.badge.key.fill")
                        }
                        .buttonStyle(.borderedProminent)
                        .disabled(connection.busy)
                        if let authError = connection.error {
                            Text(authError)
                                .font(.footnote)
                                .foregroundStyle(.red)
                                .multilineTextAlignment(.center)
                                .padding(.horizontal)
                        }
                    }
                    .padding(.vertical, 8)
                }
                ChatSessionBadge(chat: chat)
                ChatTranscript(messages: chat.messages, busy: chat.busy,
                               voice: voiceOutput, beforeSpeak: { voiceInput.stop() },
                               onEdit: { voiceInput.stop(); voiceOutput.stop(); editingMessage = $0 })
                    .id(chat.conversationID)
                if let error = chat.error {
                    Text(error).font(.footnote).foregroundStyle(.red).padding(.horizontal)
                }
                ModelSelectorRow(chat: chat)
                AttachmentBar(chat: chat)
                VoiceControls(chat: chat, input: voiceInput, output: voiceOutput)
                ChatComposer(chat: chat, beforeSend: { voiceInput.stop(); voiceOutput.stop() })
            }
            .navigationTitle("CodeTether Chat")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { toolbarContent }
            .sheet(item: $editingMessage) { MessageEditSheet(chat: chat, message: $0) }
            .sheet(isPresented: $showHistory) { ConversationListView(chat: chat) }
            .sheet(isPresented: $showSettings, onDismiss: { Task { await chat.restoreSession() } }) {
                SettingsView(model: connection)
            }
            .task { await connection.start(); await chat.restoreSession(); await chat.loadModels() }
            .onChange(of: chat.conversationID) { _, _ in voiceInput.stop(); voiceOutput.stop() }
            .onDisappear { voiceInput.stop(); if scenePhase == .active { voiceOutput.stop() } }
            .onChange(of: chat.voiceModeActive) { _, active in
                if active { voiceInput.stop(); voiceOutput.stop() }
            }
            .onChange(of: chat.replyForSpeech) { _, text in
                if let text, voiceOutput.enabled, chat.shouldReadChatReply {
                    voiceInput.stop(); voiceOutput.speak(text, messageID: chat.currentReplyID)
                }
            }
        }
    }
}