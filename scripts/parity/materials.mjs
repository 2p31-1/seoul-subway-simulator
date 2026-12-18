// Compare web materials with the Metal renderer, pixel by pixel in linear
// light. docs/metal-parity/materials.md
//   node scripts/parity/materials.mjs <folder> [lane | lane/case | lane/prefix* ...]
//     [--port 5407] [--metal path/to/seoul-metal] [--web-only | --metal-only]
import {createServer} from 'node:http'
import {createReadStream,existsSync,readdirSync,statSync} from 'node:fs'
import {mkdir,readFile,writeFile} from 'node:fs/promises'
import {spawnSync} from 'node:child_process'
import {fileURLToPath} from 'node:url'
import {extname,join,resolve} from 'node:path'
import {parseArgs} from 'node:util'
import {rolldown} from 'rolldown'
import {openBrowser} from './web.mjs'

const {values:opt,positionals}=parseArgs({allowPositionals:true,options:{port:{type:'string',default:'5407'},
  metal:{type:'string'},'web-only':{type:'boolean'},'metal-only':{type:'boolean'}}})
const [out,...terms]=positionals
if(!out){console.error('결과 폴더를 지정하세요.');process.exit(2)}
const folder=resolve(out),root=fileURLToPath(new URL('../../',import.meta.url))
const metal=resolve(opt.metal??join(root,'native/metal/target/release/seoul-metal'))
await mkdir(folder,{recursive:true})

const here=join(root,'scripts/parity/materials/')
const lanes=readdirSync(here).filter(f=>f.endsWith('.ts')&&f!=='page.ts').map(f=>f.slice(0,-3))
const entry=`import {run} from ${JSON.stringify(here+'page.ts')}
${lanes.map((l,i)=>`import {cases as c${i}} from ${JSON.stringify(here+l+'.ts')}`).join('\n')}
window.materials=terms=>run({${lanes.map((l,i)=>JSON.stringify(l)+':c'+i).join()}},terms)`
async function bundle(){
  const b=await rolldown({input:'materials',platform:'browser',logLevel:'warn',
    transform:{define:{'import.meta.env.BASE_URL':'"/"','import.meta.env.DEV':'false'}},
    plugins:[{name:'lanes',resolveId:id=>id==='materials'?'\0materials':id.endsWith('.css')?{id:'\0css',moduleSideEffects:false}:undefined,
      load:id=>id==='\0materials'?entry:id==='\0css'?{code:'',moduleType:'js'}:undefined}]})
  const {output}=await b.generate({format:'iife',codeSplitting:false})
  await b.close()
  return output.find(o=>o.type==='chunk').code
}
const fonts=[...(await readFile(join(root,'src/seoul/main.ts'),'utf8')).matchAll(/import '(@fontsource[^']+)'/g)]
  .map(m=>`<link rel="stylesheet" href="/modules/${m[1].endsWith('.css')?m[1]:m[1]+'/index.css'}">`).join('')
const types={'.json':'application/json','.jpg':'image/jpeg','.png':'image/png','.webp':'image/webp','.css':'text/css','.woff2':'font/woff2'}
let script=''
const server=createServer(async(q,r)=>{
  const url=new URL(q.url,'http://localhost'),name=decodeURIComponent(url.pathname)
  if(q.method==='POST'){
    const save=decodeURIComponent(url.search.slice(1)),parts=[]
    for await(const b of q)parts.push(b)
    if(!/^[\w.-]+$/.test(save)){r.writeHead(400).end();return}
    await writeFile(join(folder,save),Buffer.concat(parts));r.end();return
  }
  if(name==='/'){r.setHeader('content-type','text/html; charset=utf-8');r.end('<!doctype html><html lang="ko"><meta charset="utf-8">'+fonts+'<body><script src="/page.js"></script>');return}
  if(name==='/page.js'){r.setHeader('content-type','text/javascript; charset=utf-8');r.end(script);return}
  const file=name.startsWith('/modules/')?join(root,'node_modules',name.slice(9)):join(root,'public',name)
  if(name.includes('..')||!existsSync(file)||!statSync(file).isFile()){r.writeHead(404).end();return}
  r.setHeader('content-type',types[extname(file)]??'application/octet-stream')
  createReadStream(file).pipe(r)
})

const half=new Float32Array(65536)
for(let i=0;i<65536;i++){
  const e=i>>10&31,m=i&1023
  half[i]=(i&32768?-1:1)*(e===0?m*2**-24:e===31?m?NaN:Infinity:(1+m/1024)*2**(e-15))
}
const read=async file=>{const b=await readFile(file);return new Uint16Array(b.buffer.slice(b.byteOffset,b.byteOffset+b.length))}
/** Judge in display terms, so that an error in a dark tunnel counts too. */
const shown=v=>Math.sqrt(Math.min(1.5,Math.max(0,v)))

const browser=await openBrowser()
try{
  await new Promise(done=>server.listen(Number(opt.port),'127.0.0.1',done))
  const page=await browser.newPage()
  page.setDefaultTimeout(900000)
  page.on('pageerror',e=>console.error('page:',e.stack))
  page.on('console',m=>{if(m.type()==='error'||m.type()==='warning')console.error('page:',m.text().slice(0,1500))})
  if(!opt['metal-only']){
    script=await bundle()
    await page.goto('http://127.0.0.1:'+server.address().port+'/')
    const result=await page.evaluate(t=>window.materials(t),terms)
    for(const f of result.failed)console.error('실패 '+f)
    if(result.failed.length)process.exitCode=1
    let old=[]
    try{old=JSON.parse(await readFile(join(folder,'web.json'))).done}catch{}
    const names=new Set(result.done.map(d=>d.name))
    await writeFile(join(folder,'web.json'),JSON.stringify({...result,done:[...old.filter(d=>!names.has(d.name)),...result.done]},null,1))
    console.log('웹 '+result.done.length+'장면, '+result.gpu)
  }
  if(!opt['web-only']){
    const {done,size:{width,height}}=JSON.parse(await readFile(join(folder,'web.json')))
    const list=done.filter(d=>!terms.length||terms.some(t=>t===d.lane||d.lane+'/'+d.id===t||t.endsWith('*')&&(d.lane+'/'+d.id).startsWith(t.slice(0,-1))))
    const run=spawnSync(metal,['--mute','--headless','--scene-targets',folder,...list.map(d=>join(folder,d.name+'.scn'))],{stdio:'inherit'})
    if(run.status!==0)throw Error('Metal 실행 실패 '+(run.error??run.status))
    const rows=[],n=width*height
    for(const d of list)for(const [k,shot] of d.shots.entries()){
      const a=await read(join(folder,`${d.name}.${k}.web.f16`)),b=await read(join(folder,`${d.name}.${k}.metal.f16`))
      if(a.length!==b.length||a.length!==n*4)throw Error(d.name+' 화면 크기가 다름')
      const left=new Uint8Array(n*3),right=new Uint8Array(n*3),heat=new Uint8Array(n)
      let sum=0,some=0,big=0
      const bias=[0,0,0]
      for(let i=0;i<n;i++){
        let worst=0
        for(let c=0;c<3;c++){
          const u=half[a[4*i+c]],v=half[b[4*i+c]],e=shown(v)-shown(u)
          worst=Math.max(worst,Number.isFinite(e)?Math.abs(e):9)
          if(Number.isFinite(e))bias[c]+=e
          left[3*i+c]=Math.min(255,255*shown(u));right[3*i+c]=Math.min(255,255*shown(v))
        }
        sum+=worst;if(worst>.02)some++;if(worst>.1)big++
        heat[i]=Math.min(255,worst*1200)
      }
      rows.push({name:d.name+'.'+shot.id,mean:sum/n,some:some/n*100,big:big/n*100,bias:bias.map(v=>v/n)})
      const jpeg=await page.evaluate(({parts,width,height})=>{
        const canvas=document.createElement('canvas');canvas.width=width*3;canvas.height=height
        const x=canvas.getContext('2d')
        parts.forEach((s,k)=>{
          const raw=Uint8Array.from(atob(s),v=>v.charCodeAt(0)),img=x.createImageData(width,height),wide=k<2?3:1
          for(let i=0;i<width*height;i++){
            for(let c=0;c<3;c++)img.data[4*i+c]=raw[wide*i+(wide===3?c:0)]
            img.data[4*i+3]=255
          }
          x.putImageData(img,k*width,0)
        })
        return canvas.toDataURL('image/jpeg',.92).split(',')[1]
      },{parts:[left,right,heat].map(v=>Buffer.from(v).toString('base64')),width,height})
      await writeFile(join(folder,`${d.name}.${shot.id}.jpg`),Buffer.from(jpeg,'base64'))
    }
    rows.sort((p,q)=>q.some-p.some)
    const table=rows.map(r=>`${r.name.padEnd(38)} 평균 ${r.mean.toFixed(5)}  >0.02 ${r.some.toFixed(2).padStart(6)}%  >0.1 ${r.big.toFixed(2).padStart(6)}%  편향 ${r.bias.map(v=>(v<0?'':'+')+v.toFixed(4)).join(' ')}`).join('\n')
    await writeFile(join(folder,'summary.txt'),table+'\n')
    console.log(table)
  }
}finally{await browser.close();server.close()}
