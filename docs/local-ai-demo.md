# Local browser AI preview

Branch: feat/local-ai-demo. Entry: local-ai.html, linked from the existing demo header. No desktop backend changes. Existing simulated overview remains unchanged; this is an isolated prototype, not the final integrated overview.

Selectable models: a fixed allow-list of four WebLLM prebuilt models (Qwen2.5-0.5B, Llama-3.2-1B, Qwen2.5-1.5B and Qwen2.5-3B, all q4f16_1-MLC; default Qwen2.5-0.5B-Instruct-q4f16_1-MLC). The list lives in demo/local-ai-models.js and is validated in the page and again in the worker; unknown IDs are rejected before the runtime is imported. Sizes shown in the page are WebLLM estimates, not measurements. Each model has its own license (Llama 3.2 uses the Llama 3.2 Community License). Runtime: @mlc-ai/web-llm 0.2.84, dynamically imported in a dedicated module worker after consent. Requires HTTPS/localhost, WebGPU and shader-f16. No cloud inference fallback. No analytics added by the preview. Third-party runtime/model downloads expose ordinary request metadata to their hosts. Network and dependency supply-chain review remains required before release.

Hidden upper bound of 15 attempted questions per page lifetime, including follow-ups (same bound, counted separately, when the model is used in the demo's AI Overview, see demo/ai-local.js). The number is not shown; the UI only says that the browser preview is limited, and once the bound is reached it stops the worker and points to the desktop app for a better model. Refresh resets the bound; not an abuse-prevention boundary. Prompt limit 1200 characters, max output 192 tokens, context 2048 tokens. Loading timeout 10 minutes, generation timeout 2 minutes, idle timeout 3 minutes. Stop, limit, timeout or error terminates the dedicated worker. Browser controls actual memory reclamation; no instantaneous RAM release guarantee. Cached downloads remain and can be removed using browser site-data controls, which may also erase preferences. Estimates in consent are provisional; exact transfer size and peak memory have not been measured.

English preview UI only. Whole-app English default, translated language files/disclaimers, original overview replacement and chat integration remain outstanding. This preview does not fetch live sources or verify generated claims. Do not present its answers as verified or as installation approval.

## Required acceptance before leaving draft

- Browser network trace: opening page and toggling consent must not fetch runtime/model; only Start after consent may do so. Prompts must not appear in outgoing requests.
- Verify runtime CDN import, model availability, license notices, actual transfer size and inference in supported Chrome/Edge versions and target OSes; test unsupported WebGPU and missing shader-f16.
- Verify cancellation during load and generation, timeout handling, repeated clicks, stale worker messages, navigation cleanup and memory behavior.
- Send 15 questions, including follow-ups; the 16th must be disabled, the worker stopped and the desktop-app hint shown. Refresh may reset by design.
- Verify XSS strings render literally, keyboard/screen-reader behavior and narrow-screen header layout.
- Verify no unintended change to existing catalog, simulated installations or desktop builds.
- Evaluate answer accuracy, language behavior, context-overflow behavior and performance on low-memory devices. Long multi-turn input may exceed the token budget; errors must stop cleanly.

No browser inference, download-size measurement or full E2E acceptance was performed while preparing these changes. Allow-list and worker validation are covered by automated tests (tests/local-ai-models.test.cjs); CI and real-device testing are still required. This is not a promise of universal device support.
