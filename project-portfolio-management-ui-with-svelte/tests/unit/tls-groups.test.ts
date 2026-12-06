// The UI server's outbound TLS offers the post-quantum hybrid X25519MLKEM768 (service spec PQC-6;
// spec/post-quantum-cryptography/inventory.md). It takes Node's default groups, so this checks the runtime's
// default and that no source pins a list.
import { readdirSync, readFileSync } from "node:fs";
import net from "node:net";
import { join } from "node:path";
import tls from "node:tls";
import { describe, expect, it } from "vitest";

/** The first bytes a TLS client with default settings sends. */
async function clientHello(): Promise<Buffer> {
  let received: (hello: Buffer) => void;
  const hello = new Promise<Buffer>((resolve) => (received = resolve));
  const server = net.createServer((socket) => {
    const parts: Buffer[] = [];
    socket.on("data", (part: Buffer) => {
      parts.push(part);
      const all = Buffer.concat(parts);
      // A TLS record: a 5-byte header whose last two bytes are the length. A hybrid ClientHello spans packets.
      if (all.length >= 5 && all.length >= 5 + all.readUInt16BE(3)) {
        received(all);
        socket.destroy();
      }
    });
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as net.AddressInfo;
  const client = tls.connect({ host: "127.0.0.1", port });
  client.on("error", () => {});
  try {
    return await hello;
  } finally {
    client.destroy();
    server.close();
  }
}

function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return sources(path);
    return /\.(ts|js|mjs|svelte)$/.test(entry.name) ? [path] : [];
  });
}

describe("post-quantum key exchange", () => {
  it("the runtime's default ClientHello carries a hybrid key share", async () => {
    // The group, 0x11EC, and its key share's length, 1216 (0x04C0).
    const entry = Buffer.from([0x11, 0xec, 0x04, 0xc0]);
    expect((await clientHello()).includes(entry)).toBe(true);
  });

  it("no source pins the groups", () => {
    const files = [...sources("src"), "container-server.mjs"];
    expect(files.length).toBeGreaterThan(50);
    const pinned = files.filter((file) =>
      /ecdhCurve|DEFAULT_ECDH_CURVE|--tls-(min|max)-v1\.[012]|secureContext/.test(
        readFileSync(file, "utf8"),
      ),
    );
    expect(pinned).toEqual([]);
  });
});
