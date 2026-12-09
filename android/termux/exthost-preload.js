// Bun --preload shim for the Termux-hosted extension host.
//
// VS Code's host connects to process.env.VSCODE_EXTHOST_IPC_HOOK with net.Socket#connect(path). On Android the app
// runs in another UID, so the socket is loopback TCP and the hook is the port as a string. Everything else (a real
// socket path) passes through untouched.
const net = require("node:net");

if (!globalThis.__vsrustiumExthostTcp) {
	globalThis.__vsrustiumExthostTcp = true;
	const isPort = value => typeof value === "string" && /^\d+$/.test(value);
	const asPort = args => (isPort(args[0]) ? [Number(args[0]), "127.0.0.1", ...args.slice(1)] : args);

	const connect = net.Socket.prototype.connect;
	net.Socket.prototype.connect = function (...args) {
		return connect.apply(this, asPort(args));
	};

	const netConnect = net.connect;
	net.connect = function (...args) {
		return netConnect.apply(this, asPort(args));
	};
}
