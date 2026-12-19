// Node의 Math를 seoul-math(Chrome과 같은 값)의 WebAssembly로 바꾼다. 웹 모듈보다 먼저 불러온다.
import fs from 'node:fs'
const file=process.env.PORT_MATH_WASM
if(!file)throw new Error('PORT_MATH_WASM에 seoul_math.wasm 경로를 준다')
const {instance}=await WebAssembly.instantiate(fs.readFileSync(file),{})
let n=0
for(const [name,fn] of Object.entries(instance.exports))if(name.startsWith('js_')){Math[name.slice(3)]=fn;n++}
if(n<16)throw new Error('Math 함수가 빠졌다: '+n)
