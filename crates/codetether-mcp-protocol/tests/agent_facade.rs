#[path = "../../../src/mcp/types.rs"]
mod facade;
use codetether_mcp_protocol as protocol;
use std::any::TypeId;

macro_rules! same_types {
    ($($name:ident),+ $(,)?) => {$(
        assert_eq!(TypeId::of::<facade::$name>(), TypeId::of::<protocol::$name>());
    )+};
}

#[test]
fn agent_facade_preserves_every_public_type_identity() {
    same_types!(
        JsonRpcRequest,
        JsonRpcNotification,
        JsonRpcResponse,
        RequestId,
        JsonRpcError
    );
    same_types!(
        ClientCapabilities,
        RootsCapability,
        SamplingCapability,
        ServerCapabilities
    );
    same_types!(
        ToolsCapability,
        ResourcesCapability,
        PromptsCapability,
        LoggingCapability
    );
    same_types!(InitializeParams, ClientInfo, InitializeResult, ServerInfo);
    same_types!(
        McpTool,
        ToolMetadata,
        ListToolsResult,
        CallToolParams,
        CallToolResult,
        ToolContent
    );
    same_types!(
        McpResource,
        ResourceMetadata,
        ListResourcesResult,
        ReadResourceParams
    );
    same_types!(ResourceContents, ResourceContent, ReadResourceResult);
    same_types!(
        McpPrompt,
        PromptArgument,
        ListPromptsResult,
        GetPromptParams,
        PromptMessage
    );
    same_types!(PromptRole, PromptContent, GetPromptResult);
    same_types!(
        CreateMessageParams,
        SamplingMessage,
        SamplingContent,
        ModelPreferences
    );
    same_types!(
        ModelHint,
        CreateMessageResult,
        LogLevel,
        LoggingMessageParams
    );
    assert_eq!(facade::PROTOCOL_VERSION, protocol::PROTOCOL_VERSION);
    assert_eq!(facade::JSONRPC_VERSION, protocol::JSONRPC_VERSION);
}
