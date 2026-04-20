import * as vscode from 'vscode';
import * as path from 'path';
import {
    LanguageClient,
    LanguageClientOptions,
    ServerOptions,
    TransportKind,
} from 'vscode-languageclient/node';

let client: LanguageClient;

export function activate(context: vscode.ExtensionContext) {
    const serverPath = context.asAbsolutePath(path.join('bin', 'cria-lsp'));

    const serverOptions: ServerOptions = {
        run:   { command: serverPath, transport: TransportKind.stdio },
        debug: { command: serverPath, transport: TransportKind.stdio,
                 args: ['--log-level', 'debug'] },
    };

    const clientOptions: LanguageClientOptions = {
        documentSelector: [{ scheme: 'file', language: 'cria' }],
        synchronize: {
            fileEvents: vscode.workspace.createFileSystemWatcher('**/*.cria'),
        },
    };

    client = new LanguageClient('cria', 'Cria Language Server', serverOptions, clientOptions);

    // Register commands
    context.subscriptions.push(
        vscode.commands.registerCommand('cria.build', () => {
            runCriaCommand(['build']);
        }),
        vscode.commands.registerCommand('cria.run', () => {
            runCriaCommand(['run']);
        }),
        vscode.commands.registerCommand('cria.test', () => {
            runCriaCommand(['test']);
        }),
        vscode.commands.registerCommand('cria.fmt', () => {
            runCriaCommand(['fmt']);
        }),
    );

    client.start();
}

function runCriaCommand(args: string[]) {
    const terminal = vscode.window.createTerminal('Cria');
    terminal.show();
    terminal.sendText(`cria ${args.join(' ')}`);
}

export function deactivate(): Thenable<void> | undefined {
    if (!client) return undefined;
    return client.stop();
}
