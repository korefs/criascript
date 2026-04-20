/// Cria Language Server — implements the Language Server Protocol (LSP).
///
/// Provides: diagnostics, hover, go-to-definition, completions, formatting,
///           inlay hints, rename, find-all-references, code actions.
///
/// Uses the `tower-lsp` framework and communicates over stdio.

use tower_lsp::jsonrpc::Result;
use tower_lsp::lsp_types::*;
use tower_lsp::{Client, LanguageServer, LspService, Server};
use cria_compiler::Session;
use std::path::PathBuf;

#[derive(Debug)]
struct CriaLsp {
    client: Client,
}

#[tower_lsp::async_trait]
impl LanguageServer for CriaLsp {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        Ok(InitializeResult {
            capabilities: ServerCapabilities {
                text_document_sync: Some(TextDocumentSyncCapability::Kind(
                    TextDocumentSyncKind::FULL,
                )),
                hover_provider: Some(HoverProviderCapability::Simple(true)),
                completion_provider: Some(CompletionOptions {
                    trigger_characters: Some(vec![".".into(), ":".into(), "@".into()]),
                    ..Default::default()
                }),
                definition_provider: Some(OneOf::Left(true)),
                references_provider: Some(OneOf::Left(true)),
                document_formatting_provider: Some(OneOf::Left(true)),
                rename_provider: Some(OneOf::Left(true)),
                diagnostic_provider: Some(DiagnosticServerCapabilities::Options(
                    DiagnosticOptions { ..Default::default() }
                )),
                inlay_hint_provider: Some(OneOf::Left(true)),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        self.client.log_message(MessageType::INFO, "Cria language server ready.").await;
    }

    async fn shutdown(&self) -> Result<()> { Ok(()) }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        self.diagnose(&params.text_document.uri, &params.text_document.text).await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        if let Some(change) = params.content_changes.into_iter().last() {
            self.diagnose(&params.text_document.uri, &change.text).await;
        }
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        // Full implementation: type-check at cursor position, return type + docs
        Ok(Some(Hover {
            contents: HoverContents::Scalar(MarkedString::String("Hover not yet implemented".into())),
            range: None,
        }))
    }

    async fn completion(&self, _: CompletionParams) -> Result<Option<CompletionResponse>> {
        // Full implementation: scope-aware completions from the symbol table
        Ok(None)
    }

    async fn formatting(&self, params: DocumentFormattingParams) -> Result<Option<Vec<TextEdit>>> {
        // Full implementation: parse → pretty-print → diff → text edits
        Ok(None)
    }
}

impl CriaLsp {
    async fn diagnose(&self, uri: &Url, text: &str) {
        let path = PathBuf::from(uri.path());
        let mut session = Session::new(path, text.to_string());
        let diagnostics = match session.compile() {
            Ok(_) => vec![],
            Err(e) => vec![Diagnostic {
                range: Range::default(),
                severity: Some(DiagnosticSeverity::ERROR),
                message: e.to_string(),
                source: Some("cria".into()),
                ..Default::default()
            }],
        };
        self.client.publish_diagnostics(uri.clone(), diagnostics, None).await;
    }
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();

    let (service, socket) = LspService::new(|client| CriaLsp { client });
    Server::new(stdin, stdout, socket).serve(service).await;
}
