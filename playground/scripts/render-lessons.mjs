// DOM-free check. Canvas painting and Monaco token colors require Playwright.
import { build } from 'esbuild'
import { fileURLToPath } from 'node:url'
import { createRequire } from 'node:module'
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'
const root=fileURLToPath(new URL('../',import.meta.url))
const {outputFiles:[bundle]}=await build({
  absWorkingDir:root,
  stdin:{resolveDir:root,loader:'tsx',contents:[
    'import { renderToStaticMarkup } from "react-dom/server";',
    'import {Learn} from "./src/ui/Learn";',
    'import {Memory} from "./src/ui/Memory";',
    'import {topics} from "./src/ui/topics";',
    'export const pages=topics.map(t=>[t.id,renderToStaticMarkup(<Learn id={t.id} motion="hidden" open={()=>{}}/>)]);',
    'export const step=(event,i)=>renderToStaticMarkup(<Memory event={event} step={i}/>);'
  ].join('\n')},
  bundle:true, platform:'node',format:'esm',jsx:'automatic',loader:{'.css':'empty'},write:false,
  plugins:[{name:'dom-free',setup(b){
    b.onResolve({filter:/\/(editor\/setup|fleck\/Fleck)$/},args=>({path:args.path,namespace:'stand-in'}))
    b.onLoad({filter:/.*/,namespace:'stand-in'},()=>({contents:
      'export function Fleck(){return null};export const monaco={editor:{tokenize:t=>t.split("\\n").map(()=>[{type:"plain",offset:0}])}};'
    }))
  }}]
})
globalThis.require=createRequire(import.meta.url)
globalThis.localStorage={getItem:()=>null}
const {pages,step}=await import('data:text/javascript;base64,'+Buffer.from(bundle.contents).toString('base64'))
for(const [id,html] of pages){
  assert.equal((html.match(/class="book-code"/g)||[]).length,2,id)
  assert.match(html,/Open in Playground/)
  assert.match(html,/Show answer/)
  for (const label of ['main.py', 'main.rs', 'Fleck explains', 'Recorded output', 'Memory', 'On this page', 'Try it']) {
    assert.ok(html.includes(label), id+' missing '+label)
  }
  assert.doesNotMatch(html,/welcome-ascii/)
  assert.match(html,/https:\/\/doc.rust-lang.org\/book\/ch/)
}
const records=JSON.parse(readFileSync(new URL('../src/verified.json',import.meta.url)))
const {instance:{exports:engine}}=await WebAssembly.instantiate(readFileSync(new URL('../dist/oxidize.wasm',import.meta.url)))
const bytes=Buffer.from(records[0].source)
const start=engine.prepare(bytes.length)
new Uint8Array(engine.memory.buffer,start,bytes.length).set(bytes)
const ptr=engine.translate()
const event=JSON.parse(Buffer.from(engine.memory.buffer,ptr,engine.output_len()).toString()).memory[0]
assert.match(step(event,0),/Before the call/)
assert.match(step(event,1),/pointer shared/)
assert.doesNotMatch(step(event,2),/pointer shared/)
assert.match(step(event,2),/result = 50/)
console.log(pages.length,'lesson pages and 3 memory steps rendered without a DOM')
