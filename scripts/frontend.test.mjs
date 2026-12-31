import { test } from "node:test";
import assert from "node:assert/strict";
import { errorKey, messages, resolveLocale, translator } from "../src/i18n.ts";
test("locale follows the ordered system list; manual preference is independent",()=>{
  for(const language of ["zh-CN","zh-SG","zh-Hans","zh-Hans-CN","zh"]) assert.equal(resolveLocale("system",[language]),"zh-Hans");
  for(const language of ["zh-TW","zh-Hant","fr-FR","en-GB"]) assert.equal(resolveLocale("system",[language]),"en");
  assert.equal(resolveLocale("system",["zh-Hant","zh-CN"]),"zh-Hans");
  assert.equal(resolveLocale("en",["zh-CN"]),"en");
  assert.equal(resolveLocale("zh-Hans",["en-US"]),"zh-Hans");
});
test("all translations have identical named parameters and non-empty text",()=>{
  for(const [key,pair] of Object.entries(messages)) {
    assert.equal(pair.length,2,key); assert(pair.every(x=>x.trim().length),key);
    assert.deepEqual([...pair[0].matchAll(/\{\w+\}/g)].map(x=>x[0]).sort(),[...pair[1].matchAll(/\{\w+\}/g)].map(x=>x[0]).sort(),key);
  }
  assert.equal(translator("en")("fileChanges",{count:2}),"File changes (2)");
  assert.equal(translator("en")("powerSaving"),"Power saving");
  assert.equal(errorKey({code:"unsafe_path"}),"invalidPath");
  assert.equal(errorKey({code:"unrelated_path_hint"}),"operationFailed");
  assert.equal(errorKey({code:"package_interrupted"}),"packageInterrupted");
});

import { renderToStaticMarkup } from "react-dom/server";
import { ReleaseNotes } from "../src/release-notes.ts";
test("release notes group lists, escape markup and leave unsupported syntax literal", () => {
  const text = "# Title\r\n## Changes\n- **Bold**\n- `<img>`\n\n<script>\n[link](javascript:x) **";
  assert.equal(renderToStaticMarkup(ReleaseNotes({text})), "<h2>Title</h2><h3>Changes</h3><ul><li><strong>Bold</strong></li><li><code>&lt;img&gt;</code></li></ul><p>&lt;script&gt; [link](javascript:x) **</p>");
});
