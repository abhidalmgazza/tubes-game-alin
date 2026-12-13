/* tslint:disable */
/* eslint-disable */

export class Game {
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Play one turn. The recorded enemy action is its sampled intent.
     * A defeated or captured enemy does not deal damage on that turn.
     */
    act(action: string): string;
    /**
     * Advance from the current weather and retain the probabilities used for the draw.
     */
    advance_weather(): number;
    /**
     * Start a fresh encounter with full HP. Encounter 0 is the Trainer.
     */
    begin(encounter: number): boolean;
    /**
     * Return to exploration after the encounter reaches a terminal state.
     */
    leave_battle(): boolean;
    /**
     * Starters are separate from wild encounters and saved captures (IDs 1 to 3).
     * Weather IDs 0, 1, and 2 mean clear, cloudy, and rain. Unknown IDs start clear.
     */
    constructor(seed: number, weather: number, catches: Uint8Array | number[]);
    /**
     * Select a starter or a captured slime between encounters.
     */
    select_slime(id: number): boolean;
    snapshot(): string;
    /**
     * Return the enemy chain's stationary distribution in [attack, guard] order.
     */
    stationary_probabilities(): Float64Array;
}

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_game_free: (a: number, b: number) => void;
    readonly game_act: (a: number, b: number, c: number) => [number, number];
    readonly game_advance_weather: (a: number) => number;
    readonly game_begin: (a: number, b: number) => number;
    readonly game_leave_battle: (a: number) => number;
    readonly game_new: (a: number, b: number, c: number, d: number) => number;
    readonly game_select_slime: (a: number, b: number) => number;
    readonly game_snapshot: (a: number) => [number, number];
    readonly game_stationary_probabilities: (a: number) => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
