// 웹 장면을 실행하면서 정점, 인스턴스, 재질, 텍스처를 만든 웹 모듈을 함께 기록한다.
// 여러 모듈이 한 Batch에 넣은 정점도 구간마다 출처가 남으므로 합쳐진 뒤에도 모듈별로 나눌 수 있다.
// 웹 소스는 고치지 않는다. 묶을 때 아래 문자열을 찾지 못하면 실패한다.
import fs from 'node:fs'
import path from 'node:path'
import {fileURLToPath} from 'node:url'
import {rolldown} from 'rolldown'
import {sceneRenderer} from '../../native/metal/js/host/build.mjs'
import {load} from '../../native/metal/js/host/node.mjs'

export const root=fileURLToPath(new URL('../../',import.meta.url))
// 다른 모듈 대신 정점을 쌓아 주기만 하는 파일은 건너뛰고 그 앞의 호출자를 출처로 본다.
const carriers=new Set(['src/scene/geometry.ts','src/train/geometry.ts'])
const prelude=`
globalThis.trace={regions:[],object:new Map(),geometry:new Map(),material:new Map(),texture:new Map(),
  spans:new Map(),parts:new Map(),last:new WeakMap()};
const traceFrames=(e,frames)=>frames;
globalThis.traceOwner=()=>{
  const old=Error.prepareStackTrace,depth=Error.stackTraceLimit,names=globalThis.trace.regions;
  let found='';
  try{
    Error.prepareStackTrace=traceFrames;
    // 대개 가까운 곳에 있으므로 짧게 보고, 못 찾았을 때만 깊이 본다.
    search:for(const limit of [10,80]){
      Error.stackTraceLimit=limit;found='';
      const frames=new Error().stack;
      for(const f of frames){
        const name=names[f.getLineNumber()-1];
        if(!name||name[0]==='-')continue;
        if(name[0]==='+'){found||=name.slice(1);continue}
        // 재질 모음은 부르는 쪽이 월드뿐이면 스스로의 것이고, 아니면 부른 모듈의 것이다.
        if(name==='src/scene/materials.ts'){found=name;continue}
        if(found==='src/scene/materials.ts'&&name==='src/scene/world.ts')break search;
        found=name;break search;
      }
      if(frames.length<limit)break;
    }
  }finally{Error.prepareStackTrace=old;Error.stackTraceLimit=depth}
  return found||'?';
};
globalThis.traceSpan=(buffer,at)=>{
  const t=globalThis.trace,owner=globalThis.traceOwner();
  let list=t.last.get(buffer);
  if(!list)t.last.set(buffer,list=[]);
  if(!list.length||list.at(-1)[1]!==owner)list.push([at,owner]);
};
`
const swaps={
  'src/scene/geometry.ts':[
    ['    col.instances.push([matrix.clone(),new T.Color(color)])','    traceSpan(col.instances,col.instances.length)\n    col.instances.push([matrix.clone(),new T.Color(color)])'],
    ['    if(!buf){buf={p:[],uv:[],c:[],i:[]};this.meshes.set(key,buf)}','    if(!buf){buf={p:[],uv:[],c:[],i:[]};this.meshes.set(key,buf)}\n    traceSpan(buf.p,buf.p.length/3)'],
    ['      const mesh=new T.InstancedMesh(shape,material,instances.length)','      const mesh=new T.InstancedMesh(shape,material,instances.length);trace.parts.set(mesh.id,trace.last.get(instances))'],
    ['      geom.setIndex(b.i)','      geom.setIndex(b.i);trace.spans.set(geom.id,trace.last.get(b.p))']
  ],
  'src/train/geometry.ts':[
    ['    const offset=pack.pos.length/3,mid','    traceSpan(pack.pos,pack.pos.length/3)\n    const offset=pack.pos.length/3,mid'],
    ['    const i=pack.pos.length/3\n','    const i=pack.pos.length/3;traceSpan(pack.pos,i)\n'],
    ['    const g=new BufferGeometry()\n','    const g=new BufferGeometry();trace.spans.set(g.id,trace.last.get(this.pos))\n']
  ],
  'three.core.js':[
    ["Object.defineProperty( this, 'id', { value: _object3DId ++ } );","$&trace.object.set(this.id,traceOwner());"],
    ["Object.defineProperty( this, 'id', { value: _id$1 ++ } );","$&trace.geometry.set(this.id,traceOwner());"],
    ["Object.defineProperty( this, 'id', { value: _materialId ++ } );","$&trace.material.set(this.id,traceOwner());"],
    ["Object.defineProperty( this, 'id', { value: _textureId ++ } );","$&trace.texture.set(this.id,traceOwner());"]
  ]
}
/** parts를 주면 선로 칸과 역만 따로 만드는 함수까지 묶는다. */
export async function bundleTrace(file=path.join(root,'.cache/coverage/host.js'),{parts=false}={}){
  const done=new Set()
  const build=await rolldown({
    input:parts?root+'scripts/port/coverage-entry.js':root+'native/metal/js/host/entry.js',platform:'browser',logLevel:'warn',
    onLog(level,log,next){if(log.code!=='EVAL')next(level,log)},
    plugins:[{
      name:'no-css',
      resolveId(id){if(id.endsWith('.css'))return {id:'\0css',moduleSideEffects:false}},
      load(id){if(id==='\0css')return {code:'',moduleType:'js'}}
    },sceneRenderer(),{
      name:'coverage-trace',
      transform(code,id){
        const key=Object.keys(swaps).find(k=>id.endsWith('/'+k))
        if(!key)return
        for(const [from,to] of swaps[key]){
          if(code.split(from).length!==2)throw Error(`${key}에서 한 번만 나와야 하는 문자열이 ${code.split(from).length-1}번 나옴: ${from.trim()}`)
          code=code.replace(from,()=>to.replace('$&',()=>from))
        }
        done.add(key)
        return code
      }
    }]
  })
  fs.mkdirSync(path.dirname(file),{recursive:true})
  await build.write({file,format:'iife',name:'SeoulHost',codeSplitting:false,strictExecutionOrder:true,minify:false})
  await build.close()
  for(const key of Object.keys(swaps))if(!done.has(key))throw Error('묶음에 들어가지 않음: '+key)
  const source=exactMath()+prelude+fs.readFileSync(file,'utf8')
  fs.writeFileSync(file,source)
  return file
}
/** 묶음의 줄 번호 → 웹 모듈. 줄 이름의 앞글자 '-'는 대상 밖, '+'는 정점을 옮기는 파일. */
export function regions(source){
  let now=''
  const names=source.split('\n').map(line=>{
    const m=/^\s*\/\/ ((?:\.\.\/|\\0|node_modules\/|native\/|src\/|rolldown)\S*)$/.exec(line)
    if(m)now=m[1].startsWith('src/')?carriers.has(m[1])?'+'+m[1]:m[1]:'-'+m[1]
    return now
  })
  if(new Set(names).size<150)throw Error('묶음에서 모듈 경계를 찾지 못함')
  return names
}
// Node와 Chrome은 Math의 끝자리가 다르다. Rust 이식과 같은 구현(seoul-math)을 WebAssembly로 끼운다.
const replaced=['sin','cos','tan','asin','acos','atan','exp','expm1','log','log1p','log2','log10','cbrt','asinh','sinh','tanh','atan2']
// 여러 작업 폴더가 함께 쓰는 target에는 다른 소스로 만든 파일이 있을 수 있어 이 저장소의 target만 본다.
export function mathFile(){
  return [process.env.PORT_MATH_WASM,root+'native/metal/target/wasm32-unknown-unknown/release/seoul_math.wasm'].find(f=>f&&fs.existsSync(f))
}
// 모듈 상단의 상수도 이 값을 쓰도록 묶음보다 먼저 실행되는 한 줄로 만든다.
export function exactMath(){
  const file=mathFile()
  if(!file)throw Error('seoul_math.wasm이 없음. native/metal에서 cargo build -p seoul-math --release --target wasm32-unknown-unknown --target-dir target 을 먼저 실행하거나 PORT_MATH_WASM을 지정하세요.')
  const code=fs.readFileSync(file),e=new WebAssembly.Instance(new WebAssembly.Module(code),{}).exports
  for(const n of replaced)if(!e['js_'+n])throw Error('seoul_math.wasm에 js_'+n+' 이 없음')
  return `{const t=${JSON.stringify(code.toString('hex'))},b=new Uint8Array(t.length/2);for(let i=0;i<b.length;i++)b[i]=parseInt(t.slice(i*2,i*2+2),16);`+
    `const e=new WebAssembly.Instance(new WebAssembly.Module(b),{}).exports;for(const n of ${JSON.stringify(replaced)})Math[n]=e['js_'+n]}\n`
}
export function open(source,names,filename){
  const box=load(source,filename)
  box.evaluate('trace').regions=names
  return box
}

// host.open 뒤에 남은 역 작업을 끝낸다. 시계를 직접 옮겨 실행마다 같은 장면을 만든다.
const settle=async p=>{
  let seed=20261219
  // 여러 문맥이 함께 쓰는 시계를 바꾸지 않도록 이 문맥에만 둔다.
  globalThis.performance={now:()=>clock}
  Math.random=()=>((seed=Math.imul(seed,1664525)+1013904223|0)>>>0)/4294967296
  let clock=1e6
  await host.open(p)
  if(host.error)throw Error(host.error)
  let quiet=0
  for(let i=0;i<400&&quiet<3;i++){
    await new Promise(r=>setTimeout(r,0))
    host.render(clock+=250)
    quiet=host.pending()||globalThis.hostLoading?.()?0:quiet+1
  }
  const list=m=>[...m]
  return {buffer:host.take(),tally:host.tally(),errors:[...host.errors].map(String),
    trace:{object:list(trace.object),geometry:list(trace.geometry),material:list(trace.material),texture:list(trace.texture),
      spans:list(trace.spans),parts:list(trace.parts)}}
}
/** 입력 하나의 웹 장면과 출처를 돌려준다. */
export async function scene(source,names,input,filename='coverage-host.js'){
  const box=open(source,names,filename)
  box.input=JSON.stringify(input)
  const r=await box.evaluate('('+settle+')(JSON.parse(input))')
  return {bytes:Buffer.from(r.buffer),tally:{...r.tally},errors:[...r.errors],
    trace:Object.fromEntries(Object.entries(r.trace).map(([k,v])=>[k,new Map(v)]))}
}
const lists=t=>Object.fromEntries(Object.entries({object:t.object,geometry:t.geometry,material:t.material,texture:t.texture,spans:t.spans,parts:t.parts}).map(([k,m])=>[k,new Map(m)]))
/** 부품 하나의 장면. 문맥은 부르는 쪽이 여러 부품에 다시 쓴다. */
export async function part(box,request){
  box.input=JSON.stringify(request)
  const bytes=Buffer.from(await box.evaluate('part(JSON.parse(input))'))
  return {bytes,trace:lists(box.evaluate('trace'))}
}
