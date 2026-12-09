// End-to-end check of pty-daemon.js against a real PTY: one connection opens a shell, its output and exit code come
// back over the line protocol. Run with `bun android/termux/pty-daemon.test.js` (CI's runtime job, or Termux).
import assert from "node:assert";
import net from "node:net";

const port = 17000 + Math.floor(Math.random() * 1000);
const daemon = Bun.spawn(["bun", `${import.meta.dir}/pty-daemon.js`, String(port)], { stdout: "ignore", stderr: "inherit" });

function connect(retries = 100) {
	return new Promise((resolve, reject) => {
		const socket = net.connect(port, "127.0.0.1");
		socket.once("connect", () => resolve(socket));
		socket.once("error", error => {
			if (retries <= 0) return reject(error);
			setTimeout(() => connect(retries - 1).then(resolve, reject), 50);
		});
	});
}

async function run() {
	const socket = await connect();
	let output = "";
	const result = new Promise((resolve, reject) => {
		let buffer = "";
		socket.on("data", chunk => {
			buffer += chunk.toString();
			for (let newline; (newline = buffer.indexOf("\n")) !== -1; ) {
				const line = buffer.slice(0, newline);
				buffer = buffer.slice(newline + 1);
				const message = JSON.parse(line);
				if (message.data) output += Buffer.from(message.data, "base64").toString();
				if (message.exit !== undefined) resolve(message.exit);
			}
		});
		setTimeout(() => reject(new Error(`no exit; output was ${JSON.stringify(output)}`)), 10000);
	});
	socket.write(JSON.stringify({ file: "/bin/sh", args: ["-c", "echo daemon-ok; exit 3"], cwd: "/", env: {}, cols: 80, rows: 24 }) + "\n");
	assert.strictEqual(await result, 3);
	assert.match(output, /daemon-ok/);
}

let failed = false;
try {
	await run();
	console.log("pty-daemon: ok");
} catch (error) {
	console.error(error);
	failed = true;
} finally {
	daemon.kill();
}
process.exit(failed ? 1 : 0);
