// Exercises the actual Wasm ABI and guest worker without a browser or TCP listener.
// Only the reviewed sources below are executed. All recorded lessons are translated.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import {fileURLToPath} from 'node:url'
import {build} from 'esbuild'
import {compile} from '../server/compile.mjs'
import {createHash} from 'node:crypto'

process.chdir(fileURLToPath(new URL('../',import.meta.url)))
const json=path=>JSON.parse(readFileSync(path,'utf8'))
const lessons=json('src/verified.json')
const {instance:{exports:wasm}}=await WebAssembly.instantiate(readFileSync('dist/oxidize.wasm'))
function translate(source){
  const input=new TextEncoder().encode(source)
  const ptr=wasm.prepare(input.length)
  new Uint8Array(wasm.memory.buffer,ptr,input.length).set(input)
  const out=wasm.translate()
  return JSON.parse(new TextDecoder().decode(new Uint8Array(wasm.memory.buffer,out,wasm.output_len())))
}
for(const record of lessons){
  const result=translate(record.source)
  assert.equal(result.rust,record.rust,record.id)
  assert.equal(result.prediction,record.pythonOutput,record.id)
  assert.equal(record.rustOutput,record.pythonOutput)
}
const original=lessons[0].source
const changed='\n\n'+original.replace('20','25').replaceAll('scores','marks').replaceAll('total','tally')
for (const source of ['print(', 'import os','def items():\n    yield 1','for x in range(0,3,0):\n    print(x)']){
  const bad=translate(source)
  assert.equal(bad.rust,'')
  assert.match(bad.diagnostics[0].code,/^OX\d+$/)
  assert.equal(bad.diagnostics[0].severity,'error')
  const good=translate(changed)
  assert.equal(good.prediction,'55\n[12, 18, 25]\n')
  assert.equal(good.mappings[3].python.start.line,7)
  assert.deepEqual(good.memory[0].steps,[2,1,3])
}
console.log(lessons.length,'Wasm translations agree with native CLI, edits and recovery OK')

async function load(path){
  const {outputFiles:[file]}=await build({absWorkingDir:process.cwd(),entryPoints:[path],bundle:true,write:false,platform:'node',format:'esm'})
  return import('data:text/javascript;base64,'+Buffer.from(file.contents).toString('base64'))
}
const {frameAt,resolveClip}=await load('src/fleck/timing.ts')
const animations=json('dist/fleck/Fleck.json').animations
const ids='idle greeting typing thinking transpiling compiling success syntax-error compilation-error borrow-checker-error ownership-transfer immutable-borrowing mutable-borrowing memory-allocation memory-deallocation teaching inspecting-memory bug-hunting warning running-code benchmarking confused frustrated laughing click-reaction dragging landing sleeping waking-up easter-egg'.split(' ')
assert.deepEqual(Object.keys(animations),ids)
let total=0
const sheet=readFileSync('dist/fleck/Fleck-Sprites.png')
assert.equal(sheet.readUInt32BE(16),768)
assert.equal(sheet.readUInt32BE(20),1440)
for(const [row,id] of ids.entries()){
  const clip=animations[id]
  assert.equal(clip.frames.length,clip.frameCount)
  clip.frames.forEach(({x,y,w,h},i)=>{
    assert.deepEqual([x,y,w,h],[48*i,48*row,48,48])
    assert.equal(frameAt(clip,i*clip.frameDurationMs),i)
    total++
  })
  assert.equal(frameAt(clip,clip.frameCount*clip.frameDurationMs),clip.loop?0:clip.frameCount-1)
}
assert.equal(total,276)
assert.equal(resolveClip('idle',null,'sleeping'),'sleeping')
assert.equal(resolveClip('syntax-error',null,'sleeping'),'syntax-error')
assert.equal(resolveClip('teaching','landing','sleeping'),'landing')
console.log('30 clips, 276 frames, priority and timing OK')

// Call exactly the same compile middleware and WASI shim as the app.
globalThis.self={}
await load('src/run/guest.ts')
async function guest(program,source,stdin){
  let result
  self.postMessage=data=>{result=data}
  await self.onmessage({data:{program,source,stdin}})
  assert.equal(result.exit,0,result.stderr)
  return result.stdout
}
const python=readFileSync('dist/python.wasm')
for(const [source,stdin,output] of [
 ['scores = [12, 18, 25]\nprint(sum(scores))\nprint(scores)','', '55\n[12, 18, 25]\n'],
 ['print(0 < int(input()) < 9)','4\n','True\n'],
 ['age = int(input())\nprint(age + 1)','22\n','23\n'],
 ['d = {"a":2, "b":4}\nprint(d["b"], d["a"])','','4 2\n'],
 ['def f(n):\n    if n <= 1:\n        return 1\n    return n * f(n - 1)\nprint(f(5))','','120\n']
]){
  const request={method:'POST',headers:{'content-type':'application/json','x-oxidize':'compile'},async *[Symbol.asyncIterator](){yield Buffer.from(JSON.stringify({source}))}}
  let code,headers,binary
  await compile(request,{setHeader(){},writeHead(c,h){code=c;headers=h},end(b){binary=b}})
  assert.equal(code,200,typeof binary==='string'?binary:'compile failed')
  assert.equal(headers['X-Oxidize-Source'],createHash('sha256').update(translate(source).rust).digest('hex'))
  assert.equal(await guest(python,source,stdin),output)
  assert.equal(await guest(binary,undefined,stdin),output)
}
console.log('5 WASI execution pairs and compile digest checks OK')

const interactiveSource = [
  'first = input("First: ")',
  'last = input("Last: ")',
  'print("Hello", first, last)',
  'city = input("City: ")',
  'print(city)',
].join('\n')
async function interactiveGuest(stdin, supplied) {
  let result
  self.postMessage = data => { result = data }
  await self.onmessage({data: {program: python, source: interactiveSource, stdin, supplied}})
  assert.equal(result.exit, 0, result.stderr || result.stdout)
  return result
}
const firstRequest = await interactiveGuest('', 0)
assert.deepEqual(firstRequest.prompts, ['First: ', 'Last: '])
const nextRequest = await interactiveGuest('Ada\nLovelace\n', 2)
assert.deepEqual(nextRequest.prompts, ['City: '])
assert.equal(nextRequest.transcript, 'First: Ada\nLast: Lovelace\nHello Ada Lovelace\n')
const finished = await interactiveGuest('Ada\nLovelace\nLondon\n', 3)
assert.equal(finished.prompts, undefined)
assert.equal(finished.stdout, 'First: Last: Hello Ada Lovelace\nCity: London\n')
assert.equal(finished.transcript, 'First: Ada\nLast: Lovelace\nHello Ada Lovelace\nCity: London\nLondon\n')
console.log('Interactive WASI input groups, intervening output and terminal echoes OK')

// Every guided topic has fixture evidence. The example library can include additional fixtures.
const {topics}=await load('src/ui/topics.ts')
assert.equal(new Set(topics.map(t=>t.id)).size,topics.length)
const fixtureIds=new Set(lessons.map(record=>record.id))
for(const topic of topics){
  assert.ok(fixtureIds.has(topic.id),topic.id)
  assert.ok(topic.example && topic.why && topic.detail && topic.answer && topic.task)
  assert.match(topic.chapter,/^ch\d\d-\d\d-[a-z-]+$/)
}
console.log(topics.length,'complete topic records and paired examples OK')
