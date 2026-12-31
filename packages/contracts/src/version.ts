/** Version of the contracts in this package. Libraries and adapters declare the contract version they were written for. */
export const CONTRACT_VERSION = "1.0.0";

export interface Diagnostic {
  /** Stable code, for example "library.duplicate-id". */
  code: string;
  severity: "error" | "warning" | "info";
  message: string;
  /** Where it was found: a file, a library id, a field path. */
  where?: string;
}

const parse = (v: string): [number, number, number] | null => {
  const m = /^(\d+)\.(\d+)\.(\d+)$/.exec(v);
  return m ? [Number(m[1]), Number(m[2]), Number(m[3])] : null;
};

/**
 * A library or adapter written for `declared` works with this application when the major version is equal and its
 * minor version is not newer than ours (a newer minor may use fields we do not know).
 */
export function isCompatibleContract(declared: unknown, current: string = CONTRACT_VERSION): boolean {
  if (typeof declared !== "string") return false;
  const d = parse(declared);
  const c = parse(current);
  return !!d && !!c && d[0] === c[0] && d[1] <= c[1];
}

export function contractDiagnostic(declared: unknown, where: string): Diagnostic | null {
  if (isCompatibleContract(declared)) return null;
  return {
    code: "contract.incompatible",
    severity: "error",
    where,
    message: `Declared contract version ${JSON.stringify(declared)} is not compatible with ${CONTRACT_VERSION} (same major version, not newer minor).`,
  };
}
