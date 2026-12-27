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
  arguments: ['77E94013C4224D43B01347A36E09A587357FCF92BEFD14C34E0714012CCFB619', "7 10 17\n"],
  builtins: ['DE545D0A9ECED3B7B65640E1DA7890D03BF68313C4DF98262C392C80D614C626', "7 -2 8\n[-2, 0, 3, 3, 8] [3, 8, 0, -2, 3]\nFalse True True False\n"],
  sets: ['4A20ABE597B053C1BD3A5FE13BA99EAB812AD77C2B016A8D6882D3F5B0002904', "[1, 2, 3] [2, 4] [1, 2, 3] 3\nTrue True\n[1, 2, 3, 4] [2] [1, 3]\n"],
  match: ['2F78F3E7CE23412750249C9326B0712D1950628BD5180903958BC1FEB7C06D4A', "small\nsmall\nother\nthree\nother\nother\n"],
  hello: ['0DC9AB83049E2957AD24070157558A5ACFD984BBBBEF2FCC78D123B2C44550C6', "Hello, Rust!\n"],
  shadow: ['DE4B5FE4DEC13209135EDBD5CA94405B49B83ED30A43D1EBDBE17F05AB678F73', "42\nOxidise\n"],
  division: ['A0DB5036C534AA317102618F5BBCF1733B9B7DE25C7C369459AE171C0DFBD5CE', "-3 2\n-3 -2\n"],
  conditions: ['0846A6FEB2709847A901E9C1D9F135AC66881A61EDB25338DDB40F1A98AF8C55', "Eligible\n"],
  words: ['8ECAF47BD6556DEEDED65EBE5FD095D05FD3AA03952445CD30785FDCCC819F75', "t\ntsuR\nRs\n"],
  countdown: ['6F8B8AC11E96EE6C34F1196232B8C0A196458B8ABAABB5C1CC1B6275403DFEB8', "6\n4\n2\nGo!\n"],
  maps: ['6B3125CCB7EA8A503F71107203DC0D781455ADA54494F6331BB74374DFF95077', "95\n"],
  iteration: ['E3AA0A7359BE8BC018C4B752091CD47772BB9F966309B114FC067C2FD40BE05F', "[0, 4, 16]\n"],
  aliases: ['48D0628F4EC68D75FF8C1319030C4F2F2492BF3DD7B2E9DA81563E1B6CC0B79C', "[12, 10]\n"],
  recursion: ['56A3AE9B6DB564426BB063C9A41CC316B474560166727B4BD3FE633B41A11B99', "120\n"],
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
  assert.ok(!process.exitCode, 'A fixture failed. Saved evidence was left unchanged.')
  writeFileSync('playground/src/verified.json',JSON.stringify(records,null,2)+'\n')
} finally { rmSync(dir,{recursive:true,force:true}) }
