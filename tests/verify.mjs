// Only run fixed, reviewed examples. There is no path from the browser to this script.
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { readFileSync, writeFileSync, mkdtempSync, rmSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import assert from 'node:assert/strict'

process.chdir(fileURLToPath(new URL('../', import.meta.url)))
const cases = {
  functions: ['28FD7F3989C464A5FD51AAD9DA7BDB6FEA4A53945F0B72189CB492DBA2C13689', '12\n[1, 2, 3, 4, 5, 6]\n'],
  collections: ['4898882CBD2E70742D500B8A88B48A5F3050AC1530C65BC6A65B3C95A7E69F9F', 'Welcome, Ashwin\n178.5\n3\n[0, 4, 16]\n40\n'],
  details: ['32880F1F8D0E128E165C01655B5A52BFF4FB52FBE9F00E0FB6B0393E322CA61D', '0\n1\n2\nAshwin Nair\n22\n179\n179\n'],
  loops: ['98FAAECCFE6A94E476244DE02DC1B1720B893A6067D4E8ADC2E17F5E666FA1D0', 'Total: 40\nEven True\n'],
  numbers: ['96AE88B8870ABD5A36BBA38F6CC7579A74C7520BB4FFE08178AB928042242568', 'Ashwin nair\n22\n178.5\n200.5\nTrue\n4.5\n'],
  borrowing: ['9053DCC9D7C482A07206E9A1631C3F01FD7997B0C60B79EBD998AE443A22A3C4', '50\n[12, 18, 20]\n'],
  mutable: ['38DC1C6EEC4953AE9DDCCACE0A63FB7BF6E51BE8E91EC8211E6E418A386FFE81', '55\n[12, 18, 20, 5]\n'],
  move: ['45EC42005360A4E76215A5506E2EC95593A9FC347E01321CDBD1954073F104A0', '[12, 18, 20]\n50\n'],
  arithmetic: ['CFB10CC4BB5F7E345C179B1E8CEB2AE67F9E99D038258F31437FA3EC4F6E659A', 'Total\n20\n']
}
const run = (file, args, timeout=15000) => execFileSync(file,args,{timeout,encoding:'utf8',windowsHide:true}).replaceAll('\r\n','\n')
const python = process.env.PYTHON || (process.platform==='win32'?'python':'python3')
const ext = process.platform==='win32'?'.exe':''
const dir = mkdtempSync(join(tmpdir(),'oxidize-'))
const records=[]
try {
  run('cargo',['build','--locked','-p','oxidize'],180000)
  for (const [id,[digest,expected]] of Object.entries(cases).sort(([a],[b])=>Number(b==='borrowing')-Number(a==='borrowing'))){
    const source=readFileSync('examples/'+id+'.py','utf8').replaceAll('\r\n','\n')
    assert.equal(createHash('sha256').update(source).digest('hex').toUpperCase(),digest,'Unreviewed input: '+id)
    const input=join(dir,id+'.py'), output=join(dir,id+'.rs'), bin=join(dir,id+ext)
    writeFileSync(input,source)
    const {rust,prediction}=JSON.parse(run('target/debug/oxidize'+ext,[input,'--json']))
    writeFileSync(output,rust)
    run('rustc',['--edition=2021',output,'-o',bin],60000)
    const pythonOutput=run(python,['-I',input]), rustOutput=run(bin,[])
    records.push({id,source,rust,pythonOutput,rustOutput})
    console.log(id,{pythonOutput,rustOutput})
    if (pythonOutput!==rustOutput || prediction!==expected || pythonOutput!==expected) process.exitCode=1
  }
  writeFileSync('playground/src/verified.json',JSON.stringify(records,null,2)+'\n')
} finally { rmSync(dir,{recursive:true,force:true}) }
