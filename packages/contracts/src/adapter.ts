import type { CapabilityId } from "./capabilities";
import { type Diagnostic, contractDiagnostic } from "./version";

/**
 * A game adapter supplies a game's mechanics. Adapters are compiled into an authorized build; the application never
 * loads code from a library, a download or a plug-in. The application sees only this description, never the
 * adapter's own types.
 */
export interface GameAdapter {
  contractVersion: string;
  id: string;
  version: string;
  /** Library ids this adapter can drive. */
  libraries: string[];
  /** Mechanical capabilities it provides. */
  provides: CapabilityId[];
  /** Storage and file formats it can read from earlier versions of its own data, for migration. */
  legacyFormats?: string[];
}

export class AdapterRegistry {
  private readonly adapters = new Map<string, GameAdapter>();

  register(adapter: GameAdapter): Diagnostic[] {
    const c = contractDiagnostic(adapter.contractVersion, `adapter ${adapter.id}`);
    if (c) return [c];
    if (this.adapters.has(adapter.id)) return [{ code: "adapter.duplicate-id", severity: "error", message: `Adapter "${adapter.id}" is already registered.`, where: `adapter ${adapter.id}` }];
    this.adapters.set(adapter.id, adapter);
    return [];
  }
  get(id: string): GameAdapter | undefined {
    return this.adapters.get(id);
  }
  ids(): string[] {
    return [...this.adapters.keys()];
  }
  /** What the adapter for a library provides; nothing when there is none. */
  providedFor(libraryAdapterId: string | undefined): CapabilityId[] {
    return libraryAdapterId ? (this.adapters.get(libraryAdapterId)?.provides ?? []) : [];
  }
}
