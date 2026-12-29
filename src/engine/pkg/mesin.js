/* @ts-self-types="./mesin.d.ts" */

export class RoomRace {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        RoomRaceFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_roomrace_free(ptr, 0);
    }
    /**
     * @param {Uint8Array} frame
     * @returns {Float64Array}
     */
    advance(frame) {
        const ptr0 = passArray8ToWasm0(frame, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.roomrace_advance(this.__wbg_ptr, ptr0, len0);
        var v2 = getArrayF64FromWasm0(ret[0], ret[1]).slice();
        wasm.__wbindgen_free(ret[0], ret[1] * 8, 8);
        return v2;
    }
    /**
     * @param {number} seats
     * @param {number} seed
     */
    constructor(seats, seed) {
        const ret = wasm.roomrace_new(seats, seed);
        this.__wbg_ptr = ret;
        RoomRaceFinalization.register(this, this.__wbg_ptr, this);
        return this;
    }
    /**
     * @param {Uint8Array} frame
     */
    step(frame) {
        const ptr0 = passArray8ToWasm0(frame, wasm.__wbindgen_malloc);
        const len0 = WASM_VECTOR_LEN;
        wasm.roomrace_step(this.__wbg_ptr, ptr0, len0);
    }
    static warmup() {
        wasm.roomrace_warmup();
    }
}
if (Symbol.dispose) RoomRace.prototype[Symbol.dispose] = RoomRace.prototype.free;

/**
 * Does one job and hands back what came of it: the tables first, then each store as it lies. simpan: gets to see it before it leaves, to keep it for the next time.
 * @param {string} job
 * @param {Uint8Array | null | undefined} sky
 * @param {number} part
 * @param {Function | null} [simpan]
 */
export function kerja(job, sky, part, simpan) {
    const ptr0 = passStringToWasm0(job, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    var ptr1 = isLikeNone(sky) ? 0 : passArray8ToWasm0(sky, wasm.__wbindgen_malloc);
    var len1 = WASM_VECTOR_LEN;
    const ret = wasm.kerja(ptr0, len0, ptr1, len1, part, isLikeNone(simpan) ? 0 : addToExternrefTable0(simpan));
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

/**
 * The shaders by name as the page would write them, for whoever translates them beforehand (scripts/shader.mjs).
 * @param {boolean} hemat
 * @returns {object}
 */
export function shader(hemat) {
    const ret = wasm.shader(hemat);
    if (ret[2]) {
        throw takeFromExternrefTable0(ret[1]);
    }
    return takeFromExternrefTable0(ret[0]);
}

/**
 * Called by the page once its canvas is there. It starts once, however often the page asks. spawn: gives a new worker. versi: the edition of the files in public/drive.
 * @param {HTMLCanvasElement} canvas
 * @param {Function} spawn
 * @param {Function} webgl
 * @param {string} versi
 * @returns {Promise<any>}
 */
export function start(canvas, spawn, webgl, versi) {
    const ptr0 = passStringToWasm0(versi, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    const ret = wasm.start(canvas, spawn, webgl, ptr0, len0);
    return ret;
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg_Q_782e2a5a02bb9fd4: function(arg0) {
            const ret = arg0.Q;
            return ret;
        },
        __wbg___wbindgen_debug_string_a57024b9c6e4a48b: function(arg0, arg1) {
            const ret = debugString(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_is_falsy_b7464e97ddc1b7a4: function(arg0) {
            const ret = !arg0;
            return ret;
        },
        __wbg___wbindgen_is_function_5e4570eb24ffa122: function(arg0) {
            const ret = typeof(arg0) === 'function';
            return ret;
        },
        __wbg___wbindgen_is_null_7d13f41e1a2d5140: function(arg0) {
            const ret = arg0 === null;
            return ret;
        },
        __wbg___wbindgen_is_object_a2790eb24c211ea0: function(arg0) {
            const val = arg0;
            const ret = typeof(val) === 'object' && val !== null;
            return ret;
        },
        __wbg___wbindgen_is_undefined_6cff064c44e0d823: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_jsval_eq_0a18949a61670320: function(arg0, arg1) {
            const ret = arg0 === arg1;
            return ret;
        },
        __wbg___wbindgen_memory_5dc2a138835b0f8e: function() {
            const ret = wasm.memory;
            return ret;
        },
        __wbg___wbindgen_module_d70c256490b5f616: function() {
            const ret = wasmModule;
            return ret;
        },
        __wbg___wbindgen_number_get_136b9679cab35cfb: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'number' ? obj : undefined;
            getDataViewMemory0().setFloat64(arg0 + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_string_get_d154f1e671052120: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_throw_bb96b2010945f0bc: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg__wbg_cb_unref_be22cc64ae6946a0: function(arg0) {
            arg0._wbg_cb_unref();
        },
        __wbg_abort_d8615b5857e112b3: function(arg0) {
            arg0.abort();
        },
        __wbg_acos_8ad023582339b785: function(arg0) {
            const ret = Math.acos(arg0);
            return ret;
        },
        __wbg_activeElement_d26d0a6ad4770cf7: function(arg0) {
            const ret = arg0.activeElement;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_addColorStop_542faf143aa60920: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            arg0.addColorStop(arg1, getStringFromWasm0(arg2, arg3));
        }, arguments); },
        __wbg_addEventListener_3b8edc02c33d9f77: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            arg0.addEventListener(getStringFromWasm0(arg1, arg2), arg3);
        }, arguments); },
        __wbg_add_43c69c0af85151c4: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.add(getStringFromWasm0(arg1, arg2));
        }, arguments); },
        __wbg_all_a477f9fe4190fa07: function(arg0) {
            const ret = Promise.all(arg0);
            return ret;
        },
        __wbg_altKey_753fdbc251308d47: function(arg0) {
            const ret = arg0.altKey;
            return ret;
        },
        __wbg_apply_cb180996ed7fdae9: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.apply(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_arc_b5ae02e80baa74a2: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.arc(arg1, arg2, arg3, arg4, arg5);
        }, arguments); },
        __wbg_arrayBuffer_16433f17fbd74397: function() { return handleError(function (arg0) {
            const ret = arg0.arrayBuffer();
            return ret;
        }, arguments); },
        __wbg_asin_f1a9e8a7a04581d8: function(arg0) {
            const ret = Math.asin(arg0);
            return ret;
        },
        __wbg_asinh_c1815ea143e7fe95: function(arg0) {
            const ret = Math.asinh(arg0);
            return ret;
        },
        __wbg_atan2_cf83f3fa89c3ffde: function(arg0, arg1) {
            const ret = Math.atan2(arg0, arg1);
            return ret;
        },
        __wbg_atan_9aea8e66058fcd6d: function(arg0) {
            const ret = Math.atan(arg0);
            return ret;
        },
        __wbg_attack_3447d13b3868b290: function(arg0) {
            const ret = arg0.attack;
            return ret;
        },
        __wbg_beginComputePass_2fa8e991387fa675: function(arg0) {
            const ret = arg0.beginComputePass();
            return ret;
        },
        __wbg_beginComputePass_ebce1d7dd39374f7: function(arg0, arg1) {
            const ret = arg0.beginComputePass(arg1);
            return ret;
        },
        __wbg_beginPath_760a88fe1997a593: function(arg0) {
            arg0.beginPath();
        },
        __wbg_beginRenderPass_60d6e8a630cc9d38: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.beginRenderPass(arg1);
            return ret;
        }, arguments); },
        __wbg_blur_3f0715f311929c30: function() { return handleError(function (arg0) {
            arg0.blur();
        }, arguments); },
        __wbg_body_d6eca0586d628e3c: function(arg0) {
            const ret = arg0.body;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_body_eb2e7e7701fa47ae: function(arg0) {
            const ret = arg0.body;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_buffer_78291c0e094ccf99: function(arg0) {
            const ret = arg0.buffer;
            return ret;
        },
        __wbg_buffer_8117fe4dab119813: function(arg0) {
            const ret = arg0.buffer;
            return ret;
        },
        __wbg_buffer_fb0dccbb56baa31c: function(arg0) {
            const ret = arg0.buffer;
            return ret;
        },
        __wbg_byteOffset_2b1d5b10453ce198: function(arg0) {
            const ret = arg0.byteOffset;
            return ret;
        },
        __wbg_call_0f2a9af232c18fd2: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.call(arg1, arg2, arg3);
            return ret;
        }, arguments); },
        __wbg_call_1c5886ab9c57d1c7: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.call(arg1);
            return ret;
        }, arguments); },
        __wbg_call_35dba3c747ad7521: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.call(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_classList_23983f0a4979ea93: function(arg0) {
            const ret = arg0.classList;
            return ret;
        },
        __wbg_clearTimeout_4e61cface6c91ad9: function(arg0, arg1) {
            arg0.clearTimeout(arg1);
        },
        __wbg_click_cdf5981a6746a4b8: function(arg0) {
            arg0.click();
        },
        __wbg_clientX_bf415eaddddbd22c: function(arg0) {
            const ret = arg0.clientX;
            return ret;
        },
        __wbg_clip_7e42d1fcc17e942c: function(arg0) {
            arg0.clip();
        },
        __wbg_closePath_129928f5cd603a20: function(arg0) {
            arg0.closePath();
        },
        __wbg_close_923aebe6bdeee300: function(arg0) {
            arg0.close();
        },
        __wbg_close_d6b68e08eb474787: function(arg0) {
            arg0.close();
        },
        __wbg_code_1bac1fd03147d97e: function(arg0, arg1) {
            const ret = arg1.code;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_configure_cf5b6340ef2b5846: function() { return handleError(function (arg0, arg1) {
            arg0.configure(arg1);
        }, arguments); },
        __wbg_connect_d2a36cf1f5a1ec54: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.connect(arg1);
            return ret;
        }, arguments); },
        __wbg_construct_a5c4a12c650f2c30: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.construct(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_contains_db96d32718835087: function(arg0, arg1, arg2) {
            const ret = arg0.contains(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_copyBufferToBuffer_8cbdc392c5422ab5: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.copyBufferToBuffer(arg1, arg2 >>> 0, arg3, arg4 >>> 0, arg5 >>> 0);
        }, arguments); },
        __wbg_copyBufferToTexture_550950417b64ebf3: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.copyBufferToTexture(arg1, arg2, getArrayJsValueViewFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_copyExternalImageToTexture_44808560a48ef036: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.copyExternalImageToTexture(arg1, arg2, getArrayJsValueViewFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_copyTextureToBuffer_bea49208bc158909: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.copyTextureToBuffer(arg1, arg2, getArrayJsValueViewFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_copyTextureToTexture_d4b5ba7c72de4ff1: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.copyTextureToTexture(arg1, arg2, getArrayJsValueViewFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_cos_bae1b8c7e119c308: function(arg0) {
            const ret = Math.cos(arg0);
            return ret;
        },
        __wbg_createBindGroupLayout_0a23ca9c82e29505: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createBindGroupLayout(arg1);
            return ret;
        }, arguments); },
        __wbg_createBindGroup_2991c8c4025cfcb0: function(arg0, arg1) {
            const ret = arg0.createBindGroup(arg1);
            return ret;
        },
        __wbg_createBiquadFilter_343a03f0dac9a4b2: function() { return handleError(function (arg0) {
            const ret = arg0.createBiquadFilter();
            return ret;
        }, arguments); },
        __wbg_createBufferSource_3679674c3bfc1e4e: function() { return handleError(function (arg0) {
            const ret = arg0.createBufferSource();
            return ret;
        }, arguments); },
        __wbg_createBuffer_195c467956d19bbb: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createBuffer(arg1);
            return ret;
        }, arguments); },
        __wbg_createCommandEncoder_f0249ea2abd035a7: function(arg0) {
            const ret = arg0.createCommandEncoder();
            return ret;
        },
        __wbg_createComputePipeline_334567397448ab42: function(arg0, arg1) {
            const ret = arg0.createComputePipeline(arg1);
            return ret;
        },
        __wbg_createDelay_56b97e884f1826f1: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createDelay(arg1);
            return ret;
        }, arguments); },
        __wbg_createDynamicsCompressor_e0449ee30d6c1a43: function() { return handleError(function (arg0) {
            const ret = arg0.createDynamicsCompressor();
            return ret;
        }, arguments); },
        __wbg_createElement_7f42344eee7bb810: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.createElement(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_createGain_7d1b9af970ffce1b: function() { return handleError(function (arg0) {
            const ret = arg0.createGain();
            return ret;
        }, arguments); },
        __wbg_createImageBitmap_80809feb438e4067: function() { return handleError(function (arg0, arg1) {
            const ret = createImageBitmap(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_createLinearGradient_1e8aa9cec468dba5: function(arg0, arg1, arg2, arg3, arg4) {
            const ret = arg0.createLinearGradient(arg1, arg2, arg3, arg4);
            return ret;
        },
        __wbg_createMediaStreamDestination_1f77405ea12a01ef: function() { return handleError(function (arg0) {
            const ret = arg0.createMediaStreamDestination();
            return ret;
        }, arguments); },
        __wbg_createObjectURL_da379bd6bf9a91c6: function() { return handleError(function (arg0, arg1) {
            const ret = URL.createObjectURL(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_createPipelineLayout_611a91ca5b984330: function(arg0, arg1) {
            const ret = arg0.createPipelineLayout(arg1);
            return ret;
        },
        __wbg_createQuerySet_e504405d0cf38f41: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createQuerySet(arg1);
            return ret;
        }, arguments); },
        __wbg_createRenderPipelineAsync_99867e24dc426612: function(arg0, arg1) {
            const ret = arg0.createRenderPipelineAsync(arg1);
            return ret;
        },
        __wbg_createRenderPipeline_5dbc09b24b0b8b86: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createRenderPipeline(arg1);
            return ret;
        }, arguments); },
        __wbg_createSampler_543aa686463a28f6: function(arg0, arg1) {
            const ret = arg0.createSampler(arg1);
            return ret;
        },
        __wbg_createShaderModule_8ed627e185604732: function(arg0, arg1) {
            const ret = arg0.createShaderModule(arg1);
            return ret;
        },
        __wbg_createStereoPanner_773cdfaa796e52be: function() { return handleError(function (arg0) {
            const ret = arg0.createStereoPanner();
            return ret;
        }, arguments); },
        __wbg_createTexture_b358563af705b39a: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createTexture(arg1);
            return ret;
        }, arguments); },
        __wbg_createView_2411697d08dde2d5: function() { return handleError(function (arg0) {
            const ret = arg0.createView();
            return ret;
        }, arguments); },
        __wbg_createView_be8216cac2db1c67: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.createView(arg1);
            return ret;
        }, arguments); },
        __wbg_ctrlKey_8f6cb44d63052c81: function(arg0) {
            const ret = arg0.ctrlKey;
            return ret;
        },
        __wbg_currentTime_5594ee0e8ef1889a: function(arg0) {
            const ret = arg0.currentTime;
            return ret;
        },
        __wbg_data_57d8ce4eb5f0a433: function(arg0) {
            const ret = arg0.data;
            return ret;
        },
        __wbg_decodeAudioData_eeec1435eb272ff3: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.decodeAudioData(arg1);
            return ret;
        }, arguments); },
        __wbg_defineProperty_fd52ca8062acf9a6: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.defineProperty(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_delayTime_8ad51fb8fad36f35: function(arg0) {
            const ret = arg0.delayTime;
            return ret;
        },
        __wbg_destination_f6ba56e7f07829d0: function(arg0) {
            const ret = arg0.destination;
            return ret;
        },
        __wbg_destroy_0d2939e875481576: function(arg0) {
            arg0.destroy();
        },
        __wbg_destroy_dc000162e2934315: function(arg0) {
            arg0.destroy();
        },
        __wbg_devicePixelRatio_e60a2d12bfd01f78: function(arg0) {
            const ret = arg0.devicePixelRatio;
            return ret;
        },
        __wbg_dispatchWorkgroups_6805a4f9b104606a: function(arg0, arg1, arg2) {
            arg0.dispatchWorkgroups(arg1 >>> 0, arg2 >>> 0);
        },
        __wbg_documentElement_5db4560019067e32: function(arg0) {
            const ret = arg0.documentElement;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_document_ac38448dbfd31a57: function(arg0) {
            const ret = arg0.document;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_drawIndexed_14fd73ce54692c28: function(arg0, arg1) {
            arg0.drawIndexed(arg1 >>> 0);
        },
        __wbg_drawIndexed_679107598b55d715: function(arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.drawIndexed(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0, arg4, arg5 >>> 0);
        },
        __wbg_drawIndexed_8e326ffe755600fc: function(arg0, arg1, arg2, arg3) {
            arg0.drawIndexed(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0);
        },
        __wbg_draw_34c2d72b725cd1ca: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.draw(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0, arg4 >>> 0);
        },
        __wbg_draw_e96fb41b2ac5a08a: function(arg0, arg1) {
            arg0.draw(arg1 >>> 0);
        },
        __wbg_draw_f3952818a7c3a540: function(arg0, arg1, arg2) {
            arg0.draw(arg1 >>> 0, arg2 >>> 0);
        },
        __wbg_duration_d9a9f8b752f25ee9: function(arg0) {
            const ret = arg0.duration;
            return ret;
        },
        __wbg_ellipse_8cd49b99e10a6de0: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5, arg6, arg7) {
            arg0.ellipse(arg1, arg2, arg3, arg4, arg5, arg6, arg7);
        }, arguments); },
        __wbg_end_547316a6b3964b08: function(arg0) {
            arg0.end();
        },
        __wbg_end_8b93e6b4c3fd617c: function(arg0) {
            arg0.end();
        },
        __wbg_error_dd408a7b3cb542dd: function(arg0) {
            console.error(arg0);
        },
        __wbg_exitFullscreen_9a16e3653416dc0b: function(arg0) {
            arg0.exitFullscreen();
        },
        __wbg_exp_093224f80f917c5b: function(arg0) {
            const ret = Math.exp(arg0);
            return ret;
        },
        __wbg_exponentialRampToValueAtTime_a044f46fcc01ae76: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.exponentialRampToValueAtTime(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_fetch_1c92d61a37418c53: function(arg0, arg1, arg2, arg3) {
            const ret = arg0.fetch(getStringFromWasm0(arg1, arg2), arg3);
            return ret;
        },
        __wbg_fetch_6500a72da8700672: function(arg0, arg1, arg2) {
            const ret = arg0.fetch(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_fillRect_e331894b102e2946: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.fillRect(arg1, arg2, arg3, arg4);
        },
        __wbg_fillText_1b1e3dfee622d89d: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.fillText(getStringFromWasm0(arg1, arg2), arg3, arg4);
        }, arguments); },
        __wbg_fill_0c415b7394493b3e: function(arg0) {
            arg0.fill();
        },
        __wbg_finish_b5f44b0f6b82ac9e: function(arg0) {
            const ret = arg0.finish();
            return ret;
        },
        __wbg_firstElementChild_c133913f3927264c: function(arg0) {
            const ret = arg0.firstElementChild;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_frequency_3c22ce8926adb7fe: function(arg0) {
            const ret = arg0.frequency;
            return ret;
        },
        __wbg_fullscreenElement_f225b88d410fadc1: function(arg0) {
            const ret = arg0.fullscreenElement;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_gain_5d2286f1f903491e: function(arg0) {
            const ret = arg0.gain;
            return ret;
        },
        __wbg_getAudioTracks_91fbd0209735ba08: function(arg0) {
            const ret = arg0.getAudioTracks();
            return ret;
        },
        __wbg_getBindGroupLayout_0af72f0ac00f7dcc: function(arg0, arg1) {
            const ret = arg0.getBindGroupLayout(arg1 >>> 0);
            return ret;
        },
        __wbg_getBindGroupLayout_2af33a3890a0b4ae: function(arg0, arg1) {
            const ret = arg0.getBindGroupLayout(arg1 >>> 0);
            return ret;
        },
        __wbg_getContext_53c8c42beb820370: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.getContext(getStringFromWasm0(arg1, arg2), arg3);
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_getContext_71c33f14b63da593: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.getContext(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_getCurrentTexture_c34742d4298c016e: function() { return handleError(function (arg0) {
            const ret = arg0.getCurrentTexture();
            return ret;
        }, arguments); },
        __wbg_getElementById_1637d6969b003cda: function(arg0, arg1, arg2) {
            const ret = arg0.getElementById(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_getGamepads_2493dee1cac4f38b: function() { return handleError(function (arg0) {
            const ret = arg0.getGamepads();
            return ret;
        }, arguments); },
        __wbg_getItem_eb388fb8c39edb35: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg1.getItem(getStringFromWasm0(arg2, arg3));
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_getMappedRange_4ebc453f77c2634b: function() { return handleError(function (arg0) {
            const ret = arg0.getMappedRange();
            return ret;
        }, arguments); },
        __wbg_getPreferredCanvasFormat_208ef962030e46eb: function(arg0) {
            const ret = arg0.getPreferredCanvasFormat();
            return (__wbindgen_enum_GpuTextureFormat.indexOf(ret) + 1 || 102) - 1;
        },
        __wbg_getReader_533994892cd607f7: function(arg0) {
            const ret = arg0.getReader();
            return ret;
        },
        __wbg_getVideoTracks_ad955f079aac8f89: function(arg0) {
            const ret = arg0.getVideoTracks();
            return ret;
        },
        __wbg_get_70bc8da7f67ceeb7: function(arg0, arg1, arg2, arg3) {
            const ret = arg1.get(getStringFromWasm0(arg2, arg3));
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_get_971a0c45d172643f: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.get(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_get_c0c8f8d7da0c03dd: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_unchecked_e20b893aeafc3fca: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_gpu_baf1206322b2714b: function(arg0) {
            const ret = arg0.gpu;
            return ret;
        },
        __wbg_has_b94cade1bf0fa923: function(arg0, arg1, arg2) {
            const ret = arg0.has(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_hash_597d991faa794205: function() { return handleError(function (arg0, arg1) {
            const ret = arg1.hash;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_height_329ed635be24c6a3: function(arg0) {
            const ret = arg0.height;
            return ret;
        },
        __wbg_height_f2659a9165347939: function(arg0) {
            const ret = arg0.height;
            return ret;
        },
        __wbg_hidden_b4afe96ed85a4c54: function(arg0) {
            const ret = arg0.hidden;
            return ret;
        },
        __wbg_hidden_b6f7001371eaba2a: function(arg0) {
            const ret = arg0.hidden;
            return ret;
        },
        __wbg_innerHeight_047a04fc237d09df: function() { return handleError(function (arg0) {
            const ret = arg0.innerHeight;
            return ret;
        }, arguments); },
        __wbg_innerWidth_4a973110eeb5f463: function() { return handleError(function (arg0) {
            const ret = arg0.innerWidth;
            return ret;
        }, arguments); },
        __wbg_instanceof_Object_80ad464782e2bd73: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Object;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_RegExp_c7ed8b5072ff70f1: function(arg0) {
            let result;
            try {
                result = arg0 instanceof RegExp;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Window_5625ff9937037a38: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Window;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Worker_1b8b4747ce8993b2: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Worker;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_isArray_6339f732981044bf: function(arg0) {
            const ret = Array.isArray(arg0);
            return ret;
        },
        __wbg_isView_93b5cb932d4d7a58: function(arg0) {
            const ret = ArrayBuffer.isView(arg0);
            return ret;
        },
        __wbg_key_d1b2fd5ee42567c0: function(arg0, arg1) {
            const ret = arg1.key;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_knee_ea1134db5b5e200a: function(arg0) {
            const ret = arg0.knee;
            return ret;
        },
        __wbg_lastElementChild_1be9173729160ba2: function(arg0) {
            const ret = arg0.lastElementChild;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_length_1009454859bb3e03: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_36bd29c6848c2144: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_7528cf2a241bef97: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_ecfa2c63d3d0d82c: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_lineTo_b7df4b29b6bd4eec: function(arg0, arg1, arg2) {
            arg0.lineTo(arg1, arg2);
        },
        __wbg_localStorage_19bddab1e4cb2413: function() { return handleError(function (arg0) {
            const ret = arg0.localStorage;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_location_5d269cf0aa99107a: function(arg0) {
            const ret = arg0.location;
            return ret;
        },
        __wbg_log2_7d17a2e544bf4561: function(arg0) {
            const ret = Math.log2(arg0);
            return ret;
        },
        __wbg_log_1eb381eb544cbe35: function(arg0) {
            const ret = Math.log(arg0);
            return ret;
        },
        __wbg_mapAsync_68ed8b4573f04161: function(arg0, arg1) {
            const ret = arg0.mapAsync(arg1 >>> 0);
            return ret;
        },
        __wbg_matchMedia_0e2963d34f3ddd40: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.matchMedia(getStringFromWasm0(arg1, arg2));
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        }, arguments); },
        __wbg_matches_72427e51457a4411: function(arg0) {
            const ret = arg0.matches;
            return ret;
        },
        __wbg_measureText_138b46c6b2239fe9: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.measureText(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_metaKey_917f037461143e51: function(arg0) {
            const ret = arg0.metaKey;
            return ret;
        },
        __wbg_mipLevelCount_34b7f57d127d0691: function(arg0) {
            const ret = arg0.mipLevelCount;
            return ret;
        },
        __wbg_moveTo_db32db9f60c05ce3: function(arg0, arg1, arg2) {
            arg0.moveTo(arg1, arg2);
        },
        __wbg_navigator_6cfdd5fa246d910f: function(arg0) {
            const ret = arg0.navigator;
            return ret;
        },
        __wbg_new_032f5cf47e7b0cae: function() { return handleError(function () {
            const ret = new lAudioContext();
            return ret;
        }, arguments); },
        __wbg_new_0_f117d868b403dc07: function() {
            const ret = new Date();
            return ret;
        },
        __wbg_new_116be93542d39019: function() {
            const ret = new Array();
            return ret;
        },
        __wbg_new_358857d90afd5a2d: function(arg0, arg1) {
            const ret = new Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_418fb92a013d5930: function(arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = (arg0, arg1) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined_______true_(a, state0.b, arg0, arg1);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = new Promise(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        },
        __wbg_new_652118cdee90118f: function() { return handleError(function (arg0, arg1) {
            const ret = new OffscreenCanvas(arg0 >>> 0, arg1 >>> 0);
            return ret;
        }, arguments); },
        __wbg_new_77cc4f4f472aeb81: function(arg0) {
            const ret = new Uint8Array(arg0);
            return ret;
        },
        __wbg_new_ebe3e0f6837f0879: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_new_f4416560103d8b50: function(arg0, arg1, arg2, arg3) {
            const ret = new RegExp(getStringFromWasm0(arg0, arg1), getStringFromWasm0(arg2, arg3));
            return ret;
        },
        __wbg_new_f5712de39c931ddf: function() { return handleError(function () {
            const ret = new AbortController();
            return ret;
        }, arguments); },
        __wbg_new_from_slice_3eea173078478cfe: function(arg0, arg1) {
            const ret = new Uint8Array(getArrayU8FromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_from_slice_8aed4f0384605526: function(arg0, arg1) {
            const ret = new Uint32Array(getArrayU32FromWasm0(arg0, arg1));
            return ret;
        },
        __wbg_new_typed_cceaf62d8d95e9f2: function(arg0, arg1) {
            try {
                var state0 = {a: arg0, b: arg1};
                var cb0 = (arg0, arg1) => {
                    const a = state0.a;
                    state0.a = 0;
                    try {
                        return wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined_______true_(a, state0.b, arg0, arg1);
                    } finally {
                        state0.a = a;
                    }
                };
                const ret = new Promise(cb0);
                return ret;
            } finally {
                state0.a = 0;
            }
        },
        __wbg_new_with_blob_sequence_and_options_8b364538325ca812: function() { return handleError(function (arg0, arg1) {
            const ret = new Blob(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_new_with_byte_offset_and_length_042855770b1f0cf5: function(arg0, arg1, arg2) {
            const ret = new Uint32Array(arg0, arg1 >>> 0, arg2 >>> 0);
            return ret;
        },
        __wbg_new_with_byte_offset_and_length_1aca16330a3ebb0a: function(arg0, arg1, arg2) {
            const ret = new Float32Array(arg0, arg1 >>> 0, arg2 >>> 0);
            return ret;
        },
        __wbg_new_with_byte_offset_and_length_ff6e927f8d72f0c3: function(arg0, arg1, arg2) {
            const ret = new Uint8Array(arg0, arg1 >>> 0, arg2 >>> 0);
            return ret;
        },
        __wbg_new_with_html_canvas_element_and_video_frame_init_d62f1e3e6afa9c4e: function() { return handleError(function (arg0, arg1) {
            const ret = new VideoFrame(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_new_with_length_3ffc1c56427c525c: function(arg0) {
            const ret = new Uint8Array(arg0 >>> 0);
            return ret;
        },
        __wbg_new_with_number_of_channels_and_length_and_sample_rate_f01298afbd41bcf2: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = new lOfflineAudioContext(arg0 >>> 0, arg1 >>> 0, arg2);
            return ret;
        }, arguments); },
        __wbg_new_with_str_700d95be59a0a385: function() { return handleError(function (arg0, arg1) {
            const ret = new URLSearchParams(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_new_with_u8_array_sequence_and_options_a7cc7b64ed3eb153: function() { return handleError(function (arg0, arg1) {
            const ret = new Blob(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_new_with_u8_clamped_array_and_sh_d9a3bf9abac17f51: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = new ImageData(getClampedArrayU8FromWasm0(arg0, arg1), arg2 >>> 0, arg3 >>> 0);
            return ret;
        }, arguments); },
        __wbg_now_2283802bfbda617e: function(arg0) {
            const ret = arg0.now();
            return ret;
        },
        __wbg_now_8b265300afd5f2b9: function() {
            const ret = Date.now();
            return ret;
        },
        __wbg_ok_917dc17857b16c56: function(arg0) {
            const ret = arg0.ok;
            return ret;
        },
        __wbg_onSubmittedWorkDone_054da6c57fc45cd5: function(arg0) {
            const ret = arg0.onSubmittedWorkDone();
            return ret;
        },
        __wbg_pan_218a82cf38e433e6: function(arg0) {
            const ret = arg0.pan;
            return ret;
        },
        __wbg_parse_1cc93481b0865939: function() { return handleError(function (arg0, arg1) {
            const ret = JSON.parse(getStringFromWasm0(arg0, arg1));
            return ret;
        }, arguments); },
        __wbg_performance_821a3767f0dce300: function(arg0) {
            const ret = arg0.performance;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_playbackRate_31afbc2f77f7c846: function(arg0) {
            const ret = arg0.playbackRate;
            return ret;
        },
        __wbg_pointerId_c1e1cd6b32d6d017: function(arg0) {
            const ret = arg0.pointerId;
            return ret;
        },
        __wbg_pointerType_b3dafa8fb9c97016: function(arg0, arg1) {
            const ret = arg1.pointerType;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_postMessage_6dcc1574fef77104: function() { return handleError(function (arg0, arg1) {
            arg0.postMessage(arg1);
        }, arguments); },
        __wbg_postMessage_e86c0107e98b92c3: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.postMessage(arg1, arg2);
        }, arguments); },
        __wbg_postMessage_ff0d3fa36478ee89: function() { return handleError(function (arg0, arg1) {
            arg0.postMessage(arg1);
        }, arguments); },
        __wbg_pow_441f7d4d2e778ed2: function(arg0, arg1) {
            const ret = Math.pow(arg0, arg1);
            return ret;
        },
        __wbg_preventDefault_19878c58b8010668: function(arg0) {
            arg0.preventDefault();
        },
        __wbg_prototypesetcall_10722f4fde830f07: function(arg0, arg1, arg2) {
            Float32Array.prototype.set.call(getArrayF32FromWasm0(arg0, arg1), arg2);
        },
        __wbg_prototypesetcall_8cddc0588056dcdb: function(arg0, arg1, arg2) {
            Uint32Array.prototype.set.call(getArrayU32FromWasm0(arg0, arg1), arg2);
        },
        __wbg_prototypesetcall_de8e0d9553586985: function(arg0, arg1, arg2) {
            Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);
        },
        __wbg_push_adb0107829f02d75: function(arg0, arg1) {
            const ret = arg0.push(arg1);
            return ret;
        },
        __wbg_quadraticCurveTo_a215a24afde74975: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.quadraticCurveTo(arg1, arg2, arg3, arg4);
        },
        __wbg_queueMicrotask_ac694eae12e92dfb: function(arg0) {
            queueMicrotask(arg0);
        },
        __wbg_queueMicrotask_be5fe34a8f4cad4d: function(arg0) {
            const ret = arg0.queueMicrotask;
            return ret;
        },
        __wbg_queue_b9ff0a3a1e7b299d: function(arg0) {
            const ret = arg0.queue;
            return ret;
        },
        __wbg_random_b0d98802be10ff20: function() {
            const ret = Math.random();
            return ret;
        },
        __wbg_ratio_20ac77123871dc21: function(arg0) {
            const ret = arg0.ratio;
            return ret;
        },
        __wbg_read_ae34ffedeb11f034: function(arg0) {
            const ret = arg0.read();
            return ret;
        },
        __wbg_rect_6a029f8a58ef51ab: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.rect(arg1, arg2, arg3, arg4);
        },
        __wbg_release_a17bf4ba3a491166: function(arg0) {
            const ret = arg0.release;
            return ret;
        },
        __wbg_reload_4640945d13a6e37c: function() { return handleError(function (arg0) {
            arg0.reload();
        }, arguments); },
        __wbg_removeItem_a7bebfec650435c7: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.removeItem(getStringFromWasm0(arg1, arg2));
        }, arguments); },
        __wbg_repeat_8afe4eb608701a7e: function(arg0) {
            const ret = arg0.repeat;
            return ret;
        },
        __wbg_replace_b9d88072d7c356a3: function(arg0, arg1, arg2, arg3) {
            const ret = arg0.replace(arg1, getStringFromWasm0(arg2, arg3));
            return ret;
        },
        __wbg_requestAnimationFrame_bcb3ce6247e27dd4: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.requestAnimationFrame(arg1);
            return ret;
        }, arguments); },
        __wbg_resolveQuerySet_3ac0722541490935: function(arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.resolveQuerySet(arg1, arg2 >>> 0, arg3 >>> 0, arg4, arg5 >>> 0);
        },
        __wbg_resolve_020f95d838c6ef25: function(arg0) {
            const ret = Promise.resolve(arg0);
            return ret;
        },
        __wbg_restore_653c5983fd272877: function(arg0) {
            arg0.restore();
        },
        __wbg_resume_d3c27715f0790def: function() { return handleError(function (arg0) {
            const ret = arg0.resume();
            return ret;
        }, arguments); },
        __wbg_revokeObjectURL_709bc205d98c34ba: function() { return handleError(function (arg0, arg1) {
            URL.revokeObjectURL(getStringFromWasm0(arg0, arg1));
        }, arguments); },
        __wbg_rotate_a336b44fd427ec64: function() { return handleError(function (arg0, arg1) {
            arg0.rotate(arg1);
        }, arguments); },
        __wbg_save_7009f8e8dfaf525f: function(arg0) {
            arg0.save();
        },
        __wbg_scale_24018e6bc6a96f74: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.scale(arg1, arg2);
        }, arguments); },
        __wbg_search_e85b52d847b83659: function() { return handleError(function (arg0, arg1) {
            const ret = arg1.search;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_setBindGroup_a01c8a0cd9db37e9: function(arg0, arg1, arg2) {
            arg0.setBindGroup(arg1 >>> 0, arg2);
        },
        __wbg_setBindGroup_f52dbc6c4cd61333: function(arg0, arg1, arg2) {
            arg0.setBindGroup(arg1 >>> 0, arg2);
        },
        __wbg_setIndexBuffer_4317e7c01cd85444: function(arg0, arg1, arg2) {
            arg0.setIndexBuffer(arg1, __wbindgen_enum_GpuIndexFormat[arg2]);
        },
        __wbg_setItem_b0bb6a578106db69: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.setItem(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_setPipeline_af51c0fc8f714bde: function(arg0, arg1) {
            arg0.setPipeline(arg1);
        },
        __wbg_setPipeline_ef803e1f9237f14e: function(arg0, arg1) {
            arg0.setPipeline(arg1);
        },
        __wbg_setProperty_684ce273e28a7037: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.setProperty(getStringFromWasm0(arg1, arg2), getStringFromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_setScissorRect_42def9a70f3d1260: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.setScissorRect(arg1 >>> 0, arg2 >>> 0, arg3 >>> 0, arg4 >>> 0);
        },
        __wbg_setTargetAtTime_f63d5cd5a2770f2e: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.setTargetAtTime(arg1, arg2, arg3);
            return ret;
        }, arguments); },
        __wbg_setTimeout_8be4960d8ad2bb76: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.setTimeout(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_setValueAtTime_b5ac53fd475d9953: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.setValueAtTime(arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_setVertexBuffer_a53bffe3ae8e9221: function(arg0, arg1, arg2) {
            arg0.setVertexBuffer(arg1 >>> 0, arg2);
        },
        __wbg_setVertexBuffer_a60017d8780ba595: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.setVertexBuffer(arg1 >>> 0, arg2, arg3 >>> 0, arg4 >>> 0);
        },
        __wbg_setViewport_4582416f8de7adf8: function(arg0, arg1, arg2, arg3, arg4, arg5, arg6) {
            arg0.setViewport(arg1, arg2, arg3, arg4, arg5, arg6);
        },
        __wbg_set_8155bb79a948541b: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = Reflect.set(arg0, arg1, arg2);
            return ret;
        }, arguments); },
        __wbg_set_862c439a342a8818: function(arg0, arg1, arg2) {
            arg0.set(arg1, arg2 >>> 0);
        },
        __wbg_set_buffer_ef94b43a403b11b5: function(arg0, arg1) {
            arg0.buffer = arg1;
        },
        __wbg_set_disabled_a44ebf7a81556935: function(arg0, arg1) {
            arg0.disabled = arg1 !== 0;
        },
        __wbg_set_download_602973d1dd39bdc8: function(arg0, arg1, arg2) {
            arg0.download = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_fillStyle_0613e54d2aa04a75: function(arg0, arg1, arg2) {
            arg0.fillStyle = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_fillStyle_af7d0e90423986b9: function(arg0, arg1) {
            arg0.fillStyle = arg1;
        },
        __wbg_set_font_cb31872ffc00c18f: function(arg0, arg1, arg2) {
            arg0.font = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_height_d72f2b76484a44de: function(arg0, arg1) {
            arg0.height = arg1 >>> 0;
        },
        __wbg_set_hidden_bad5dd4b41558b96: function(arg0, arg1) {
            arg0.hidden = arg1 !== 0;
        },
        __wbg_set_href_4fab988857d37334: function(arg0, arg1, arg2) {
            arg0.href = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_lineCap_b77be99f7486b9b2: function(arg0, arg1, arg2) {
            arg0.lineCap = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_lineJoin_5d94d9af9414835e: function(arg0, arg1, arg2) {
            arg0.lineJoin = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_lineWidth_ba72a5e23be85501: function(arg0, arg1) {
            arg0.lineWidth = arg1;
        },
        __wbg_set_loopEnd_eb619374524eea87: function(arg0, arg1) {
            arg0.loopEnd = arg1;
        },
        __wbg_set_loopStart_027ff34802b9f657: function(arg0, arg1) {
            arg0.loopStart = arg1;
        },
        __wbg_set_loop_bc093f3615a9c343: function(arg0, arg1) {
            arg0.loop = arg1 !== 0;
        },
        __wbg_set_onclick_4d2a7dbf3f734065: function(arg0, arg1) {
            arg0.onclick = arg1;
        },
        __wbg_set_onerror_b63034829f16949e: function(arg0, arg1) {
            arg0.onerror = arg1;
        },
        __wbg_set_onmessage_6f838578941fe42d: function(arg0, arg1) {
            arg0.onmessage = arg1;
        },
        __wbg_set_search_f9eb53b665572ab1: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.search = getStringFromWasm0(arg1, arg2);
        }, arguments); },
        __wbg_set_strokeStyle_713b01e8c87927dc: function(arg0, arg1, arg2) {
            arg0.strokeStyle = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_textAlign_b5c911678779ab6f: function(arg0, arg1, arg2) {
            arg0.textAlign = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_textBaseline_9f520c08f010476c: function(arg0, arg1, arg2) {
            arg0.textBaseline = getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_textContent_e027901c7bc836b5: function(arg0, arg1, arg2) {
            arg0.textContent = arg1 === 0 ? undefined : getStringFromWasm0(arg1, arg2);
        },
        __wbg_set_type_d562e549e7af23a7: function(arg0, arg1) {
            arg0.type = __wbindgen_enum_BiquadFilterType[arg1];
        },
        __wbg_set_value_6d46c7f2499ffadd: function(arg0, arg1) {
            arg0.value = arg1;
        },
        __wbg_set_width_36ef6630b22fc519: function(arg0, arg1) {
            arg0.width = arg1 >>> 0;
        },
        __wbg_signal_58449b7eb331d1be: function(arg0) {
            const ret = arg0.signal;
            return ret;
        },
        __wbg_sin_5ce9dbb099430203: function(arg0) {
            const ret = Math.sin(arg0);
            return ret;
        },
        __wbg_size_86ca1114f3d8af74: function(arg0) {
            const ret = arg0.size;
            return ret;
        },
        __wbg_start_5a5d205deab917c6: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.start(arg1, arg2);
        }, arguments); },
        __wbg_start_f2a1f4ed432f9992: function() { return handleError(function (arg0, arg1) {
            arg0.start(arg1);
        }, arguments); },
        __wbg_state_9fc509eed5d4784b: function(arg0) {
            const ret = arg0.state;
            return (__wbindgen_enum_AudioContextState.indexOf(ret) + 1 || 4) - 1;
        },
        __wbg_static_accessor_GLOBAL_THIS_466428f93b4eaa76: function() {
            const ret = typeof globalThis === 'undefined' ? null : globalThis;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_GLOBAL_c7aea38d4de089bc: function() {
            const ret = typeof global === 'undefined' ? null : global;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_SELF_42d4fae05e59267a: function() {
            const ret = typeof self === 'undefined' ? null : self;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_static_accessor_WINDOW_e0db14a0eba6a812: function() {
            const ret = typeof window === 'undefined' ? null : window;
            return isLikeNone(ret) ? 0 : addToExternrefTable0(ret);
        },
        __wbg_status_b0de02a07fd7d927: function(arg0) {
            const ret = arg0.status;
            return ret;
        },
        __wbg_stop_0dbd3c9fea75f13a: function() { return handleError(function (arg0) {
            arg0.stop();
        }, arguments); },
        __wbg_stop_cc77d005d1079919: function() { return handleError(function (arg0, arg1) {
            arg0.stop(arg1);
        }, arguments); },
        __wbg_stream_94c3e04e6832d4d5: function(arg0) {
            const ret = arg0.stream;
            return ret;
        },
        __wbg_stringify_f93a4ebae9231922: function() { return handleError(function (arg0) {
            const ret = JSON.stringify(arg0);
            return ret;
        }, arguments); },
        __wbg_strokeRect_356c64a6638aae2f: function(arg0, arg1, arg2, arg3, arg4) {
            arg0.strokeRect(arg1, arg2, arg3, arg4);
        },
        __wbg_strokeText_49e9c0f0166216ed: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.strokeText(getStringFromWasm0(arg1, arg2), arg3, arg4);
        }, arguments); },
        __wbg_stroke_0b44d2eabd75ae66: function(arg0) {
            arg0.stroke();
        },
        __wbg_style_f09d6445af3dd2c6: function(arg0) {
            const ret = arg0.style;
            return ret;
        },
        __wbg_subarray_a4cc58201c7359fd: function(arg0, arg1, arg2) {
            const ret = arg0.subarray(arg1 >>> 0, arg2 >>> 0);
            return ret;
        },
        __wbg_submit_bd1b779eb9cfeeb1: function(arg0, arg1, arg2) {
            arg0.submit(getArrayJsValueViewFromWasm0(arg1, arg2));
        },
        __wbg_suspend_1a76515b500c012f: function() { return handleError(function (arg0) {
            const ret = arg0.suspend();
            return ret;
        }, arguments); },
        __wbg_tagName_d9b3dd11c1a47e27: function(arg0, arg1) {
            const ret = arg1.tagName;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_tan_0a20455f5641b029: function(arg0) {
            const ret = Math.tan(arg0);
            return ret;
        },
        __wbg_tanh_f04245506ab89fed: function(arg0) {
            const ret = Math.tanh(arg0);
            return ret;
        },
        __wbg_terminate_ce8875dabb0fdeb6: function(arg0) {
            arg0.terminate();
        },
        __wbg_test_6285b71f4d5247da: function(arg0, arg1, arg2) {
            const ret = arg0.test(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_textContent_a8ab419abd77b63c: function(arg0, arg1) {
            const ret = arg1.textContent;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        },
        __wbg_then_7026b513a94278a8: function(arg0, arg1) {
            const ret = arg0.then(arg1);
            return ret;
        },
        __wbg_then_72819b8d4e081fb5: function(arg0, arg1, arg2) {
            const ret = arg0.then(arg1, arg2);
            return ret;
        },
        __wbg_threshold_5e9b94f339968a9a: function(arg0) {
            const ret = arg0.threshold;
            return ret;
        },
        __wbg_toDataURL_8a38f254be224bc4: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            const ret = arg1.toDataURL(getStringFromWasm0(arg2, arg3), arg4);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_toFixed_caecb192691f2f1d: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.toFixed(arg1);
            return ret;
        }, arguments); },
        __wbg_toISOString_b46c64435d15bf81: function(arg0) {
            const ret = arg0.toISOString();
            return ret;
        },
        __wbg_toLocaleString_1bfe8cc247c8a0dd: function(arg0, arg1, arg2) {
            const ret = arg0.toLocaleString(getStringFromWasm0(arg1, arg2));
            return ret;
        },
        __wbg_toggle_1685b562d64dc3b6: function() { return handleError(function (arg0, arg1, arg2) {
            const ret = arg0.toggle(getStringFromWasm0(arg1, arg2));
            return ret;
        }, arguments); },
        __wbg_toggle_b3c8c8f750f23b8a: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            const ret = arg0.toggle(getStringFromWasm0(arg1, arg2), arg3 !== 0);
            return ret;
        }, arguments); },
        __wbg_translate_98b2f14a8e027488: function() { return handleError(function (arg0, arg1, arg2) {
            arg0.translate(arg1, arg2);
        }, arguments); },
        __wbg_unmap_dccf6417970e579d: function(arg0) {
            arg0.unmap();
        },
        __wbg_userAgent_adc3e375481683f8: function() { return handleError(function (arg0, arg1) {
            const ret = arg1.userAgent;
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32(arg0 + 4 * 1, len1, true);
            getDataViewMemory0().setInt32(arg0 + 4 * 0, ptr1, true);
        }, arguments); },
        __wbg_warn_6408cbf12ddb3a3f: function(arg0, arg1) {
            console.warn(arg0, arg1);
        },
        __wbg_warn_917d7f727ab78481: function(arg0) {
            console.warn(arg0);
        },
        __wbg_warn_ee28149ca3d208d8: function(arg0, arg1, arg2, arg3) {
            console.warn(arg0, arg1, arg2, arg3);
        },
        __wbg_width_2032c737bb41fed9: function(arg0) {
            const ret = arg0.width;
            return ret;
        },
        __wbg_width_20a4245f8941072f: function(arg0) {
            const ret = arg0.width;
            return ret;
        },
        __wbg_width_64eb09b40bf1526e: function(arg0) {
            const ret = arg0.width;
            return ret;
        },
        __wbg_writeBuffer_f6bedc10889bfedc: function() { return handleError(function (arg0, arg1, arg2, arg3) {
            arg0.writeBuffer(arg1, arg2 >>> 0, arg3);
        }, arguments); },
        __wbg_writeBuffer_f9470ac76f28dc1f: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4) {
            arg0.writeBuffer(arg1, arg2 >>> 0, getArrayU8FromWasm0(arg3, arg4));
        }, arguments); },
        __wbg_writeTexture_0546acc9ebf7081c: function() { return handleError(function (arg0, arg1, arg2, arg3, arg4, arg5) {
            arg0.writeTexture(arg1, arg2, arg3, getArrayJsValueViewFromWasm0(arg4, arg5));
        }, arguments); },
        __wbindgen_cast_0000000000000001: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref, Externref], shim_idx: 50, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000002: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 27, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000003: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 52, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1_);
            return ret;
        },
        __wbindgen_cast_0000000000000004: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Externref], shim_idx: 575, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__core_37adf5fa73ae8b92___result__Result_____wasm_bindgen_9cb8ae2168a2fcfe___JsError___true_);
            return ret;
        },
        __wbindgen_cast_0000000000000005: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [F64, F64, F64], shim_idx: 35, ret: Result(Unit), inner_ret: Some(Result(Unit)) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__f64__f64__core_37adf5fa73ae8b92___result__Result_____wasm_bindgen_9cb8ae2168a2fcfe___JsValue___true_);
            return ret;
        },
        __wbindgen_cast_0000000000000006: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [F64, I32, NamedExternref("Function")], shim_idx: 37, ret: NamedExternref("Promise<any>"), inner_ret: Some(NamedExternref("Promise<any>")) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__i32__js_sys_e37515a6b2e33214___Function__js_sys_e37515a6b2e33214___Promise__true_);
            return ret;
        },
        __wbindgen_cast_0000000000000007: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [F64, Option(F64)], shim_idx: 33, ret: NamedExternref("Promise<any>"), inner_ret: Some(NamedExternref("Promise<any>")) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__core_37adf5fa73ae8b92___option__Option_f64___js_sys_e37515a6b2e33214___Promise__true_);
            return ret;
        },
        __wbindgen_cast_0000000000000008: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [F64], shim_idx: 31, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000009: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [F64], shim_idx: 56, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64______true__1_);
            return ret;
        },
        __wbindgen_cast_000000000000000a: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("Event")], shim_idx: 52, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1__9);
            return ret;
        },
        __wbindgen_cast_000000000000000b: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("MessageEvent")], shim_idx: 52, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1__10);
            return ret;
        },
        __wbindgen_cast_000000000000000c: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [NamedExternref("Uint8Array"), F64], shim_idx: 29, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Uint8Array__f64______true_);
            return ret;
        },
        __wbindgen_cast_000000000000000d: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Option(F64)], shim_idx: 23, ret: NamedExternref("Promise<any>"), inner_ret: Some(NamedExternref("Promise<any>")) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___core_37adf5fa73ae8b92___option__Option_f64___js_sys_e37515a6b2e33214___Promise__true_);
            return ret;
        },
        __wbindgen_cast_000000000000000e: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [Option(U32)], shim_idx: 25, ret: String, inner_ret: Some(String) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___core_37adf5fa73ae8b92___option__Option_u32___alloc_b0db6b553fd57a76___string__String__true_);
            return ret;
        },
        __wbindgen_cast_000000000000000f: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [U32, U8, U32], shim_idx: 45, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u32__u8__u32______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000010: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [U8, F64], shim_idx: 43, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__f64______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000011: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [U8, NamedExternref("Uint8Array")], shim_idx: 39, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__js_sys_e37515a6b2e33214___Uint8Array______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000012: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [U8, String], shim_idx: 41, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__alloc_b0db6b553fd57a76___string__String______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000013: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 16, ret: Externref, inner_ret: Some(Externref) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__true_);
            return ret;
        },
        __wbindgen_cast_0000000000000014: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 16, ret: NamedExternref("Uint8Array"), inner_ret: Some(NamedExternref("Uint8Array")) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__true__19);
            return ret;
        },
        __wbindgen_cast_0000000000000015: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 48, ret: Unit, inner_ret: Some(Unit) }, mutable: false }) -> Externref`.
            const ret = makeClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke_______true_);
            return ret;
        },
        __wbindgen_cast_0000000000000016: function(arg0, arg1) {
            // Cast intrinsic for `Closure(Closure { owned: true, function: Function { arguments: [], shim_idx: 58, ret: Unit, inner_ret: Some(Unit) }, mutable: true }) -> Externref`.
            const ret = makeMutClosure(arg0, arg1, wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke_______true__1_);
            return ret;
        },
        __wbindgen_cast_0000000000000017: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_cast_0000000000000018: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            const offset = table.grow(4);
            table.set(0, undefined);
            table.set(offset + 0, undefined);
            table.set(offset + 1, null);
            table.set(offset + 2, true);
            table.set(offset + 3, false);
        },
    };
    return {
        __proto__: null,
        "./mesin_bg.js": import0,
    };
}

const lAudioContext = (typeof AudioContext !== 'undefined' ? AudioContext : (typeof webkitAudioContext !== 'undefined' ? webkitAudioContext : undefined));
const lOfflineAudioContext = (typeof OfflineAudioContext !== 'undefined' ? OfflineAudioContext : (typeof webkitOfflineAudioContext !== 'undefined' ? webkitOfflineAudioContext : undefined));
function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke_______true_(arg0, arg1) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke_______true_(arg0, arg1);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke_______true__1_(arg0, arg1) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke_______true__1_(arg0, arg1);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__true_(arg0, arg1) {
    const ret = wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__true_(arg0, arg1);
    return ret;
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__true__19(arg0, arg1) {
    const ret = wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__true__19(arg0, arg1);
    return ret;
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true_(arg0, arg1, arg2);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1_(arg0, arg1, arg2);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1__9(arg0, arg1, arg2) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1__9(arg0, arg1, arg2);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1__10(arg0, arg1, arg2) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true__1__10(arg0, arg1, arg2);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__core_37adf5fa73ae8b92___result__Result_____wasm_bindgen_9cb8ae2168a2fcfe___JsError___true_(arg0, arg1, arg2) {
    const ret = wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__core_37adf5fa73ae8b92___result__Result_____wasm_bindgen_9cb8ae2168a2fcfe___JsError___true_(arg0, arg1, arg2);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___wasm_bindgen_9cb8ae2168a2fcfe___JsValue__wasm_bindgen_9cb8ae2168a2fcfe___JsValue______true_(arg0, arg1, arg2, arg3);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined_______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined___js_sys_e37515a6b2e33214___Function_fn_wasm_bindgen_9cb8ae2168a2fcfe___JsValue_____wasm_bindgen_9cb8ae2168a2fcfe___sys__Undefined_______true_(arg0, arg1, arg2, arg3);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Uint8Array__f64______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___js_sys_e37515a6b2e33214___Uint8Array__f64______true_(arg0, arg1, arg2, arg3);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__js_sys_e37515a6b2e33214___Uint8Array______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__js_sys_e37515a6b2e33214___Uint8Array______true_(arg0, arg1, arg2, arg3);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u32__u8__u32______true_(arg0, arg1, arg2, arg3, arg4) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u32__u8__u32______true_(arg0, arg1, arg2, arg3, arg4);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__alloc_b0db6b553fd57a76___string__String______true_(arg0, arg1, arg2, arg3) {
    const ptr0 = passStringToWasm0(arg3, wasm.__wbindgen_malloc, wasm.__wbindgen_realloc);
    const len0 = WASM_VECTOR_LEN;
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__alloc_b0db6b553fd57a76___string__String______true_(arg0, arg1, arg2, ptr0, len0);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__f64______true_(arg0, arg1, arg2, arg3) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___u8__f64______true_(arg0, arg1, arg2, arg3);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___core_37adf5fa73ae8b92___option__Option_f64___js_sys_e37515a6b2e33214___Promise__true_(arg0, arg1, arg2) {
    const ret = wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___core_37adf5fa73ae8b92___option__Option_f64___js_sys_e37515a6b2e33214___Promise__true_(arg0, arg1, !isLikeNone(arg2), isLikeNone(arg2) ? 0 : arg2);
    return ret;
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64______true_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64______true_(arg0, arg1, arg2);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64______true__1_(arg0, arg1, arg2) {
    wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64______true__1_(arg0, arg1, arg2);
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___core_37adf5fa73ae8b92___option__Option_u32___alloc_b0db6b553fd57a76___string__String__true_(arg0, arg1, arg2) {
    let deferred1_0;
    let deferred1_1;
    try {
        const ret = wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___core_37adf5fa73ae8b92___option__Option_u32___alloc_b0db6b553fd57a76___string__String__true_(arg0, arg1, isLikeNone(arg2) ? Number.MAX_SAFE_INTEGER : (arg2) >>> 0);
        deferred1_0 = ret[0];
        deferred1_1 = ret[1];
        return getStringFromWasm0(ret[0], ret[1]);
    } finally {
        wasm.__wbindgen_free(deferred1_0, deferred1_1, 1);
    }
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__i32__js_sys_e37515a6b2e33214___Function__js_sys_e37515a6b2e33214___Promise__true_(arg0, arg1, arg2, arg3, arg4) {
    const ret = wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__i32__js_sys_e37515a6b2e33214___Function__js_sys_e37515a6b2e33214___Promise__true_(arg0, arg1, arg2, arg3, arg4);
    return ret;
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__core_37adf5fa73ae8b92___option__Option_f64___js_sys_e37515a6b2e33214___Promise__true_(arg0, arg1, arg2, arg3) {
    const ret = wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__core_37adf5fa73ae8b92___option__Option_f64___js_sys_e37515a6b2e33214___Promise__true_(arg0, arg1, arg2, !isLikeNone(arg3), isLikeNone(arg3) ? 0 : arg3);
    return ret;
}

function wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__f64__f64__core_37adf5fa73ae8b92___result__Result_____wasm_bindgen_9cb8ae2168a2fcfe___JsValue___true_(arg0, arg1, arg2, arg3, arg4) {
    const ret = wasm.wasm_bindgen_9cb8ae2168a2fcfe___convert__closures_____invoke___f64__f64__f64__core_37adf5fa73ae8b92___result__Result_____wasm_bindgen_9cb8ae2168a2fcfe___JsValue___true_(arg0, arg1, arg2, arg3, arg4);
    if (ret[1]) {
        throw takeFromExternrefTable0(ret[0]);
    }
}


const __wbindgen_enum_AudioContextState = ["suspended", "running", "closed"];


const __wbindgen_enum_BiquadFilterType = ["lowpass", "highpass", "bandpass", "lowshelf", "highshelf", "peaking", "notch", "allpass"];


const __wbindgen_enum_GpuIndexFormat = ["uint16", "uint32"];


const __wbindgen_enum_GpuTextureFormat = ["r8unorm", "r8snorm", "r8uint", "r8sint", "r16unorm", "r16snorm", "r16uint", "r16sint", "r16float", "rg8unorm", "rg8snorm", "rg8uint", "rg8sint", "r32uint", "r32sint", "r32float", "rg16unorm", "rg16snorm", "rg16uint", "rg16sint", "rg16float", "rgba8unorm", "rgba8unorm-srgb", "rgba8snorm", "rgba8uint", "rgba8sint", "bgra8unorm", "bgra8unorm-srgb", "rgb9e5ufloat", "rgb10a2uint", "rgb10a2unorm", "rg11b10ufloat", "rg32uint", "rg32sint", "rg32float", "rgba16unorm", "rgba16snorm", "rgba16uint", "rgba16sint", "rgba16float", "rgba32uint", "rgba32sint", "rgba32float", "stencil8", "depth16unorm", "depth24plus", "depth24plus-stencil8", "depth32float", "depth32float-stencil8", "bc1-rgba-unorm", "bc1-rgba-unorm-srgb", "bc2-rgba-unorm", "bc2-rgba-unorm-srgb", "bc3-rgba-unorm", "bc3-rgba-unorm-srgb", "bc4-r-unorm", "bc4-r-snorm", "bc5-rg-unorm", "bc5-rg-snorm", "bc6h-rgb-ufloat", "bc6h-rgb-float", "bc7-rgba-unorm", "bc7-rgba-unorm-srgb", "etc2-rgb8unorm", "etc2-rgb8unorm-srgb", "etc2-rgb8a1unorm", "etc2-rgb8a1unorm-srgb", "etc2-rgba8unorm", "etc2-rgba8unorm-srgb", "eac-r11unorm", "eac-r11snorm", "eac-rg11unorm", "eac-rg11snorm", "astc-4x4-unorm", "astc-4x4-unorm-srgb", "astc-5x4-unorm", "astc-5x4-unorm-srgb", "astc-5x5-unorm", "astc-5x5-unorm-srgb", "astc-6x5-unorm", "astc-6x5-unorm-srgb", "astc-6x6-unorm", "astc-6x6-unorm-srgb", "astc-8x5-unorm", "astc-8x5-unorm-srgb", "astc-8x6-unorm", "astc-8x6-unorm-srgb", "astc-8x8-unorm", "astc-8x8-unorm-srgb", "astc-10x5-unorm", "astc-10x5-unorm-srgb", "astc-10x6-unorm", "astc-10x6-unorm-srgb", "astc-10x8-unorm", "astc-10x8-unorm-srgb", "astc-10x10-unorm", "astc-10x10-unorm-srgb", "astc-12x10-unorm", "astc-12x10-unorm-srgb", "astc-12x12-unorm", "astc-12x12-unorm-srgb"];
const RoomRaceFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_roomrace_free(ptr, 1));

function addToExternrefTable0(obj) {
    const idx = wasm.__externref_table_alloc();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

const CLOSURE_DTORS = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(state => wasm.__wbindgen_destroy_closure(state.a, state.b));

function debugString(val) {
    // primitive types
    const type = typeof val;
    if (type == 'number' || type == 'boolean' || val == null) {
        return  `${val}`;
    }
    if (type == 'string') {
        return `"${val}"`;
    }
    if (type == 'symbol') {
        const description = val.description;
        if (description == null) {
            return 'Symbol';
        } else {
            return `Symbol(${description})`;
        }
    }
    if (type == 'function') {
        const name = val.name;
        if (typeof name == 'string' && name.length > 0) {
            return `Function(${name})`;
        } else {
            return 'Function';
        }
    }
    // objects
    if (Array.isArray(val)) {
        const length = val.length;
        let debug = '[';
        if (length > 0) {
            debug += debugString(val[0]);
        }
        for(let i = 1; i < length; i++) {
            debug += ', ' + debugString(val[i]);
        }
        debug += ']';
        return debug;
    }
    // Test for built-in
    const builtInMatches = /\[object ([^\]]+)\]/.exec(toString.call(val));
    let className;
    if (builtInMatches && builtInMatches.length > 1) {
        className = builtInMatches[1];
    } else {
        // Failed to match the standard '[object ClassName]'
        return toString.call(val);
    }
    if (className == 'Object') {
        // we're a user defined class or Object
        // JSON.stringify avoids problems with cycles, and is generally much
        // easier than looping through ownProperties of `val`.
        try {
            return 'Object(' + JSON.stringify(val) + ')';
        } catch (_) {
            return 'Object';
        }
    }
    // errors
    if (val instanceof Error) {
        return `${val.name}: ${val.message}\n${val.stack}`;
    }
    // TODO we could test for more things here, like `Set`s and `Map`s.
    return className;
}

function getArrayF32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayF64FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getFloat64ArrayMemory0().subarray(ptr / 8, ptr / 8 + len);
}

function getArrayJsValueViewFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    const mem = getDataViewMemory0();
    const result = [];
    for (let i = ptr; i < ptr + 4 * len; i += 4) {
        result.push(wasm.__wbindgen_externrefs.get(mem.getUint32(i, true)));
    }
    return result;
}

function getArrayU32FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint32ArrayMemory0().subarray(ptr / 4, ptr / 4 + len);
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

function getClampedArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ClampedArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

let cachedFloat32ArrayMemory0 = null;
function getFloat32ArrayMemory0() {
    if (cachedFloat32ArrayMemory0 === null || cachedFloat32ArrayMemory0.byteLength === 0) {
        cachedFloat32ArrayMemory0 = new Float32Array(wasm.memory.buffer);
    }
    return cachedFloat32ArrayMemory0;
}

let cachedFloat64ArrayMemory0 = null;
function getFloat64ArrayMemory0() {
    if (cachedFloat64ArrayMemory0 === null || cachedFloat64ArrayMemory0.byteLength === 0) {
        cachedFloat64ArrayMemory0 = new Float64Array(wasm.memory.buffer);
    }
    return cachedFloat64ArrayMemory0;
}

function getStringFromWasm0(ptr, len) {
    return decodeText(ptr >>> 0, len);
}

let cachedUint32ArrayMemory0 = null;
function getUint32ArrayMemory0() {
    if (cachedUint32ArrayMemory0 === null || cachedUint32ArrayMemory0.byteLength === 0) {
        cachedUint32ArrayMemory0 = new Uint32Array(wasm.memory.buffer);
    }
    return cachedUint32ArrayMemory0;
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

let cachedUint8ClampedArrayMemory0 = null;
function getUint8ClampedArrayMemory0() {
    if (cachedUint8ClampedArrayMemory0 === null || cachedUint8ClampedArrayMemory0.byteLength === 0) {
        cachedUint8ClampedArrayMemory0 = new Uint8ClampedArray(wasm.memory.buffer);
    }
    return cachedUint8ClampedArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_exn_store(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function makeClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1 };
    const real = (...args) => {

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        try {
            return f(state.a, state.b, ...args);
        } finally {
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function makeMutClosure(arg0, arg1, f) {
    const state = { a: arg0, b: arg1, cnt: 1 };
    const real = (...args) => {

        // First up with a closure we increment the internal reference
        // count. This ensures that the Rust closure environment won't
        // be deallocated while we're invoking it.
        state.cnt++;
        const a = state.a;
        state.a = 0;
        try {
            return f(a, state.b, ...args);
        } finally {
            state.a = a;
            real._wbg_cb_unref();
        }
    };
    real._wbg_cb_unref = () => {
        if (--state.cnt === 0) {
            wasm.__wbindgen_destroy_closure(state.a, state.b);
            state.a = 0;
            CLOSURE_DTORS.unregister(state);
        }
    };
    CLOSURE_DTORS.register(real, state, state);
    return real;
}

function passArray8ToWasm0(arg, malloc) {
    const ptr = malloc(arg.length * 1, 1) >>> 0;
    getUint8ArrayMemory0().set(arg, ptr / 1);
    WASM_VECTOR_LEN = arg.length;
    return ptr;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__externref_table_dealloc(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(ptr, len) {
    numBytesDecoded += len;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true, fatal: true });
        cachedTextDecoder.decode();
        numBytesDecoded = len;
    }
    return cachedTextDecoder.decode(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedFloat32ArrayMemory0 = null;
    cachedFloat64ArrayMemory0 = null;
    cachedUint32ArrayMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    cachedUint8ClampedArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;


    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }


    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
