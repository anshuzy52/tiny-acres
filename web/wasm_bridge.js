// Bridge between wasm-bindgen's generated ES module loader and macroquad's
// miniquad runtime (mq_js_bundle.js). The runtime expects its own `wasm_memory`
// and `wasm_exports` globals to be populated before wasm-bindgen invokes the
// module start function. Wrapping WebAssembly instantiation lets us publish the
// instance exports at exactly the right moment.
(function () {
  "use strict";

  function publish(instance) {
    if (instance && instance.exports) {
      if (instance.exports.memory) {
        globalThis.wasm_memory = instance.exports.memory;
      }
      globalThis.wasm_exports = instance.exports;
    }
  }

  const originalStreaming = WebAssembly.instantiateStreaming;
  if (originalStreaming) {
    WebAssembly.instantiateStreaming = function (source, imports) {
      return originalStreaming.call(this, source, imports).then(function (result) {
        publish(result.instance);
        return result;
      });
    };
  }

  const originalInstantiate = WebAssembly.instantiate;
  WebAssembly.instantiate = function (source, imports) {
    return originalInstantiate.apply(this, arguments).then(function (result) {
      publish(result instanceof WebAssembly.Instance ? result : result.instance);
      return result;
    });
  };
})();
