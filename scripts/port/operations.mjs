// 웹 운행 모듈의 기준 출력을 만든다. node scripts/port/operations.mjs <seoul_math.wasm> <출력 폴더>
// Math를 Chrome과 같은 값으로 바꾼 뒤에 웹 모듈을 불러온다.
import fs from 'node:fs'
import path from 'node:path'
const [wasm,dir]=process.argv.slice(2)
const {instance}=await WebAssembly.instantiate(fs.readFileSync(wasm))
for(const [name,f] of Object.entries(instance.exports))if(name.startsWith('js_'))Math[name.slice(3)]=f
const cases=await import('./cases/operations.mjs')
fs.mkdirSync(dir,{recursive:true})
const save=(name,value)=>fs.writeFileSync(path.join(dir,name+'.json'),JSON.stringify(value))
save('branches',cases.branches())
save('clocks',cases.clocks())
save('systems',cases.systems())
let n=0
for await(const trip of cases.operations()){
  save('trip-'+String(n++).padStart(2,'0'),trip)
  console.log(trip.key,trip.dir,trip.way,trip.ticks.length,trip.ticks.at(-1).more[0],'risk',Math.max(...trip.ticks.map(t=>t.sim[8])).toFixed(2))
}
