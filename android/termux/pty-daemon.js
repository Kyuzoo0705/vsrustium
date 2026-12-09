// PTY daemon for the Android APK: the shell lives in Termux (the APK cannot exec another app's binaries), so every
// terminal is a loopback connection here. One connection per terminal, newline-delimited JSON:
//   app: {file,args,cwd,env,cols,rows} opens the PTY, then {input} / {resize} / {kill}
//   here: {pid}, then {data} (base64) and {exit}
// Started by the app with RUN_COMMAND (run-pty-daemon.sh <port>).
const port = Number(process.argv[2]);
if (!Number.isInteger(port) || port <= 0) {
	console.error("usage: bun pty-daemon.js <port>");
	process.exit(2);
}

const send = (socket, message) => {
	try {
		socket.write(JSON.stringify(message) + "\n");
	} catch {
		// The app closed the connection; the close handler kills the shell.
	}
};

function handle(socket, state, line) {
	const message = JSON.parse(line);
	if (!state.terminal) {
		const { file, args = [], cwd, env = {}, cols = 80, rows = 24 } = message;
		// Whichever of the terminal and the process reports the exit first sends it once, after the last output.
		const finish = code => {
			if (state.done) return;
			state.done = true;
			setTimeout(() => {
				send(socket, { exit: code });
				try {
					terminal.close();
				} catch {}
				try {
					socket.end();
				} catch {}
			}, 50);
		};
		const terminal = new Bun.Terminal({
			cols,
			rows,
			data(_terminal, chunk) {
				send(socket, { data: Buffer.from(chunk).toString("base64") });
			},
			exit(_terminal, code) {
				finish(code);
			},
		});
		let proc;
		try {
			// The app's env is kept minimal (it never ran a login shell); Termux's own env carries PATH.
			proc = Bun.spawn([file, ...args], { cwd, env: { ...process.env, TERM: "xterm-256color", ...env }, terminal });
		} catch (error) {
			send(socket, { data: Buffer.from(`\r\n${error.message}\r\n`).toString("base64") });
			send(socket, { exit: 127 });
			return;
		}
		state.terminal = terminal;
		state.proc = proc;
		proc.exited.then(finish);
		send(socket, { pid: proc.pid });
		return;
	}
	if (typeof message.input === "string") {
		state.terminal.write(Buffer.from(message.input, "base64"));
	} else if (Array.isArray(message.resize)) {
		state.terminal.resize(message.resize[0], message.resize[1]);
	} else if (typeof message.kill === "number") {
		try {
			state.proc.kill(message.kill);
		} catch {}
	}
}

Bun.listen({
	hostname: "127.0.0.1",
	port,
	socket: {
		open(socket) {
			socket.data = { buffer: Buffer.alloc(0), terminal: null, proc: null };
		},
		data(socket, chunk) {
			const state = socket.data;
			state.buffer = Buffer.concat([state.buffer, chunk]);
			for (let newline; (newline = state.buffer.indexOf(0x0a)) !== -1; ) {
				const line = state.buffer.subarray(0, newline).toString();
				state.buffer = state.buffer.subarray(newline + 1);
				try {
					handle(socket, state, line);
				} catch {
					// A malformed line must not take the daemon (and every other terminal) down.
				}
			}
		},
		close(socket) {
			const state = socket.data;
			try {
				state.proc?.kill(1);
			} catch {}
			try {
				state.terminal?.close();
			} catch {}
		},
	},
});
