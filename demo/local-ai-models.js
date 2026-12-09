/* Allow-list of local browser AI models. Shared by the preview page and checked by tests.
 * Sizes are WebLLM estimates (GPU memory), not measurements made by Appmenu. */
(function (root, factory) {
  const api = factory();
  if (typeof module === 'object' && module.exports) module.exports = api;
  else root.AppmenuLocalAiModels = api;
})(typeof self !== 'undefined' ? self : this, function () {
  'use strict';
  const MODELS = Object.freeze([
    Object.freeze({id: 'Qwen2.5-0.5B-Instruct-q4f16_1-MLC', label: 'Qwen2.5 0.5B', size: '~0.9 GB', note: 'Smallest and fastest to load. Default.'}),
    Object.freeze({id: 'Llama-3.2-1B-Instruct-q4f16_1-MLC', label: 'Llama 3.2 1B', size: '~0.9 GB', note: 'Small. Llama 3.2 is distributed under the separate Llama 3.2 Community License from Meta.'}),
    Object.freeze({id: 'Qwen2.5-1.5B-Instruct-q4f16_1-MLC', label: 'Qwen2.5 1.5B', size: '~1.6 GB', note: 'Better answers, slower to load.'}),
    Object.freeze({id: 'Qwen2.5-3B-Instruct-q4f16_1-MLC', label: 'Qwen2.5 3B', size: '~2.5 GB', note: 'Largest option. Needs a strong GPU and plenty of memory; may fail on older devices.'})
  ]);
  const DEFAULT_ID = MODELS[0].id;
  const ids = () => MODELS.map(m => m.id);
  const isAllowed = id => typeof id === 'string' && MODELS.some(m => m.id === id);
  const get = id => MODELS.find(m => m.id === id) || null;
  const describe = id => {
    const m = get(id);
    return m ? m.label + ': estimated ' + m.size + ' of GPU memory (WebLLM estimate, not measured here). ' + m.note + ' Each model has its own license; check its model page before further use.' : '';
  };
  return Object.freeze({MODELS, DEFAULT_ID, ids, isAllowed, get, describe});
});
