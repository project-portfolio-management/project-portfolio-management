// Read a secret from either an environment variable or a mounted `_FILE` path.
// Matches the service's `secret_file::read_env_or_file` contract: blank values count as unset,
// setting both fails closed, and one trailing line ending is stripped from secret files.
import { readFileSync } from "node:fs";

export function readEnvOrFile(
  value: string | undefined,
  filePath: string | undefined,
  name: string,
  fileName: string,
): string | undefined {
  const direct = (value ?? "").trim();
  const path = (filePath ?? "").trim();
  if (direct && path) {
    throw new Error(`set either ${name} or ${fileName}, not both`);
  }
  if (direct) return direct;
  if (!path) return undefined;
  let raw: string;
  try {
    raw = readFileSync(path, "utf8");
  } catch {
    throw new Error(`${fileName} could not be read`);
  }
  const stripped = raw.replace(/\r?\n$/, "");
  if (!stripped.trim()) {
    throw new Error(`${fileName} is empty`);
  }
  return stripped;
}
