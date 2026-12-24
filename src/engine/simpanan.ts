// Keeps what the workers have built in the browser's private folder for this page, one file for each job. Where there is no such folder, or no room, everything is built again as before.

type Bytes = Uint8Array<ArrayBuffer>;
// only workers have these, and the types here are those of a page
type Buku = { read(b: ArrayBufferView, o: { at: number }): number; write(b: ArrayBufferView, o: { at: number }): number; truncate(n: number): void; getSize(): number; flush(): void; close(): void };
const buka = (h: FileSystemFileHandle) => (h as unknown as { createSyncAccessHandle(): Promise<Buku> }).createSyncAccessHandle();
const isi = (d: FileSystemDirectoryHandle) => (d as unknown as { keys(): AsyncIterable<string> }).keys();
/** Belongs to exactly this engine and these files. Empty while developing: the engine may change under the page. */
const EDISI = process.env.EDISI_DUNIA ?? "";
const DIR = "dunia";
/** The first bytes of a file: what it is, then how long each store is. Written last, so a file that was cut off is never taken for a whole one. */
const KEPALA = 64;
const TANDA = 0x47_4e_59_31;

async function folder(create: boolean) {
  const root = await navigator.storage.getDirectory();
  const dir = await root.getDirectoryHandle(DIR, { create });
  return { dir, own: await dir.getDirectoryHandle(EDISI, { create }) };
}

/** The stores of a job as one piece each, or nothing. */
export async function ambil(name: string): Promise<Bytes[] | null> {
  if (!EDISI) return null;
  try {
    const { own } = await folder(false);
    const f = await buka(await own.getFileHandle(name));
    try {
      const head = new Uint32Array(KEPALA / 4);
      f.read(head, { at: 0 });
      const sizes = [...head.subarray(2, 2 + head[1])];
      if (head[0] !== TANDA || f.getSize() !== sizes.reduce((a, n) => a + n, KEPALA)) return null;
      let at = KEPALA;
      return sizes.map((n) => {
        const b = new Uint8Array(n);
        if (f.read(b, { at }) !== n) throw new Error(`${name} is too short`);
        at += n;
        return b;
      });
    } finally {
      f.close();
    }
  } catch {
    return null;
  }
}

/** Opens the file beforehand, because the engine hands its stores over in one go: what comes back writes them down. */
export async function simpan(name: string): Promise<((stores: Bytes[][]) => void) | undefined> {
  if (!EDISI) return undefined;
  try {
    // never the last room on a device
    const { quota = 0, usage = 0 } = await navigator.storage.estimate();
    if (quota - usage < 2e9) return undefined;
    const { dir, own } = await folder(true);
    for await (const old of isi(dir)) if (old !== EDISI) await dir.removeEntry(old, { recursive: true });
    const f = await buka(await own.getFileHandle(name, { create: true }));
    return (stores) => {
      try {
        f.truncate(0);
        let at = KEPALA;
        for (const b of stores.flat()) at += f.write(b, { at });
        f.flush();
        const sizes = stores.map((l) => l.reduce((n, b) => n + b.length, 0));
        f.write(new Uint32Array([TANDA, sizes.length, ...sizes]), { at: 0 });
      } catch {
        // full, most likely: it is built again next time
        f.truncate(0);
      } finally {
        f.close();
      }
    };
  } catch {
    return undefined;
  }
}
