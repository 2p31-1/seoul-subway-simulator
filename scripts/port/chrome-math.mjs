// Node의 Math.*를 Chrome과 같은 값으로 바꾼다. Node 26과 Chrome 158은 V8 버전이 달라 끝자리가 다르다.
// 파일은 cargo build -p seoul-math --release --target wasm32-unknown-unknown 으로 만든다.
import fs from 'node:fs'
export function useChromeMath(file=process.env.PORT_MATH_WASM){
  if(!file)throw Error('PORT_MATH_WASM에 seoul_math.wasm 경로를 지정하세요.')
  const {exports}=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(file)))
  for(const name of ['sin','cos','tan','asin','acos','atan','atan2','exp','expm1','log','log1p','log2','log10','cbrt','asinh','sinh','tanh']){
    const f=exports['js_'+name]
    if(!f)throw Error('seoul_math.wasm에 '+name+' 없음')
    // 인자 하나짜리 함수에 배열의 map이 넘기는 나머지 인자가 들어가지 않게 감싼다.
    Math[name]=name==='atan2'?(y,x)=>f(+y,+x):x=>f(+x)
  }
}
