/* tslint:disable */
/* eslint-disable */

export class RoomRace {
    free(): void;
    [Symbol.dispose](): void;
    advance(frame: Uint8Array): Float64Array;
    constructor(seats: number, seed: number);
    step(frame: Uint8Array): void;
    static warmup(): void;
}

/**
 * Does one job and hands back what came of it: the tables first, then each store as it lies. simpan: gets to see it before it leaves, to keep it for the next time.
 */
export function kerja(job: string, sky: Uint8Array | null | undefined, part: number, simpan?: Function | null): void;

/**
 * The shaders by name as the page would write them, for whoever translates them beforehand (scripts/shader.mjs).
 */
export function shader(hemat: boolean): object;

/**
 * Called by the page once its canvas is there. It starts once, however often the page asks. spawn: gives a new worker. versi: the edition of the files in public/drive.
 */
export function start(canvas: HTMLCanvasElement, spawn: Function, webgl: Function, versi: string): Promise<any>;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_roomrace_free: (a: number, b: number) => void;
    readonly kerja: (a: number, b: number, c: number, d: number, e: number, f: number) => [number, number];
    readonly roomrace_advance: (a: number, b: number, c: number) => [number, number];
    readonly roomrace_new: (a: number, b: number) => number;
    readonly roomrace_step: (a: number, b: number, c: number) => void;
    readonly shader: (a: number) => [number, number, number];
    readonly start: (a: any, b: any, c: any, d: number, e: number) => any;
    readonly roomrace_warmup: () => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__core_37adf5fa73ae8b92___option__Option_f64___js_sys_e37515a6b2e33214___Promise__true_: (a: number, b: number, c: number, d: number, e: number) => any;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__i32__js_sys_e37515a6b2e33214___Function__js_sys_e37515a6b2e33214___Promise__true_: (a: number, b: number, c: number, d: number, e: any) => any;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64______true_: (a: number, b: number, c: number) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64______true__1_: (a: number, b: number, c: number) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__f64__f64__core_37adf5fa73ae8b92___result__Result_____wasm_bindgen_9cb8ae2168a2fcfe___JsValue___true_: (a: number, b: number, c: number, d: number, e: number) => [number, number];
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___core_37adf5fa73ae8b92___option__Option_f64___js_sys_e37515a6b2e33214___Promise__true_: (a: number, b: number, c: number, d: number) => any;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Uint8Array__f64______true_: (a: number, b: number, c: any, d: number) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___core_37adf5fa73ae8b92___option__Option_u32___alloc_b0db6b553fd57a76___string__String__true_: (a: number, b: number, c: number) => [number, number];
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__f64______true_: (a: number, b: number, c: number, d: number) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u32__u8__u32______true_: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__alloc_b0db6b553fd57a76___string__String______true_: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__core_37adf5fa73ae8b92___result__Result_____wasm_bindgen_9cb8ae2168a2fcfe___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__js_sys_e37515a6b2e33214___Uint8Array______true_: (a: number, b: number, c: number, d: any) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1__9: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1__10: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__true_: (a: number, b: number) => any;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__true__19: (a: number, b: number) => any;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke_______true_: (a: number, b: number) => void;
    readonly wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke_______true__1_: (a: number, b: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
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
export default function __wbg_init (module_or_path: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
