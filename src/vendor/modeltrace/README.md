# ModelTrace vendored runtime

Source: https://github.com/xqy2006/ModelTrace
Commit: 9dfc8ae9e6a162b5a7f27e088bf7db7e2ecca6ab

fingerprint-core.js and challenge-browser.js are unmodified upstream browser
implementations. unified_bank.json is the same reference bank, compacted as JSON.
The accompanying MIT LICENSE applies to these upstream files. The declarations
are local integration glue. No credentials or replies are sent to ModelTrace.

The V6 bank contains 23 reference candidates, including GPT-6.1 Sol and Terra,
GPT-6.2 Sol and Astra, and GPT-6.3 Astra. The matching challenge generator, portable scorer
and full reference bank are versioned together. GPT-5.5 is retained as a
historical reference and is excluded from the request options.

metadata.json records the upstream bank hash, the compacted package hash, source
commit and paired JavaScript hashes. The compacted bank is compared as parsed
JSON; packaged JSON and JavaScript hashes use UTF-8 with LF line endings. The UI reads the candidate
count from this small metadata file without eagerly loading the reference bank.
The Codex monitoring plugin and its hooks are not part of this integration.

The V6 scorer can reject attribution and reports an unknown-source probability.
The leading reference candidate is shown as a match only when the scorer
accepts it. Statistical attribution cannot establish model identity.
