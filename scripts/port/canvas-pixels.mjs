// 웹의 캔버스 그리기 함수를 Chrome에서 실제 글꼴로 실행하고 명령, 화소, 글자 폭을 남긴다.
//   node scripts/port/canvas-pixels.mjs <폴더> <모듈> [--every n [--from k]] [--only 글자] [--cpu] [--plain-fonts] [--port 5469]
// 게임처럼 GPU 캔버스에 그린다. --cpu는 장면 묶음을 기록할 때와 같은 CPU 캔버스다.
// --plain-fonts는 이 컴퓨터에 따로 설치한 글꼴(서울남산체, 코레일체 등)이 없는 것처럼 그린다.
// --every n은 n장마다 한 장, --from k는 그 가운데 k번째(0부터)다. 큰 모듈은 k를 바꿔 나누어 본다.
// 모듈은 scripts/port/canvas/<모듈>.mjs. 결과 <모듈>-<n>.scn은 예제 canvas-replay가 읽는다.
import {createServer} from 'node:http'
import {createReadStream,createWriteStream,existsSync,statSync} from 'node:fs'
import {mkdir,readFile} from 'node:fs/promises'
import {pipeline} from 'node:stream/promises'
import {fileURLToPath} from 'node:url'
import {extname,join,resolve} from 'node:path'
import {parseArgs} from 'node:util'
import {rolldown} from 'rolldown'
import {openBrowser} from '../parity/web.mjs'

const {values:opt,positionals:[out,name]}=parseArgs({allowPositionals:true,options:{port:{type:'string',default:'5469'},
  every:{type:'string',default:'1'},from:{type:'string',default:'0'},only:{type:'string',default:''},cpu:{type:'boolean',default:false},
  'plain-fonts':{type:'boolean',default:false}}})
if(!out||!name||!/^[\w-]+$/.test(name)){console.error('canvas-pixels.mjs <폴더> <모듈> [--every n] [--only 글자]');process.exit(2)}
const folder=resolve(out),root=fileURLToPath(new URL('../../',import.meta.url))
await mkdir(folder,{recursive:true})
const entry=`import cases from ${JSON.stringify(join(root,'scripts/port/canvas',name+'.mjs'))}
import {start} from ${JSON.stringify(join(root,'scripts/port/canvas-pixels.page.js'))}
start(cases)`
const build=await rolldown({input:'cases',platform:'browser',logLevel:'warn',
  transform:{define:{'import.meta.env.BASE_URL':'"/"','import.meta.env.DEV':'false'}},
  plugins:[{name:'cases',resolveId:id=>id==='cases'?'\0cases':id.endsWith('.css')?{id:'\0css',moduleSideEffects:false}:undefined,
    load:id=>id==='\0cases'?entry:id==='\0css'?{code:'',moduleType:'js'}:undefined}]})
const script=(await build.generate({format:'iife',codeSplitting:false})).output.find(o=>o.type==='chunk').code
await build.close()

// 글꼴과 스타일은 게임 화면과 같은 것을 쓴다.
const styles=[...(await readFile(join(root,'src/seoul/main.ts'),'utf8')).matchAll(/import '(@fontsource[^']+)'/g)]
  .map(m=>'/modules/'+(m[1].endsWith('.css')?m[1]:m[1]+'/index.css')).concat('/style.css')
const html='<!doctype html><html lang="ko"><meta charset="utf-8">'+styles.map(s=>`<link rel="stylesheet" href="${s}">`).join('')+'<body><script src="/page.js"></script>'
const types={'.json':'application/json','.jpg':'image/jpeg','.png':'image/png','.webp':'image/webp','.css':'text/css','.woff2':'font/woff2'}
const server=createServer(async(q,r)=>{
  const path=decodeURIComponent(new URL(q.url,'http://localhost').pathname)
  if(q.method==='POST'){
    const save=path.slice(1)
    if(!/^[\w.-]+$/.test(save)){r.writeHead(400).end();return}
    await pipeline(q,createWriteStream(join(folder,save)));r.end();return
  }
  if(path==='/favicon.ico'){r.writeHead(204).end();return}
  if(path==='/'){r.setHeader('content-type','text/html; charset=utf-8');r.end(html);return}
  if(path==='/page.js'){r.setHeader('content-type','text/javascript; charset=utf-8');r.end(script);return}
  const file=path==='/style.css'?join(root,'src/seoul/style.css'):path.startsWith('/modules/')?join(root,'node_modules',path.slice(9)):join(root,'public',path)
  if(path.includes('..')||!existsSync(file)||!statSync(file).isFile()){r.writeHead(404).end();return}
  r.setHeader('content-type',types[extname(file)]??'application/octet-stream')
  createReadStream(file).pipe(r)
})
const browser=await openBrowser()
try{
  await new Promise(done=>server.listen(Number(opt.port),'127.0.0.1',done))
  const page=await browser.newPage()
  page.setDefaultTimeout(900000)
  page.on('pageerror',e=>console.error('page:',e.stack))
  page.on('console',m=>{if(m.type()==='error')console.error('page:',m.text().slice(0,1500))})
  await page.goto('http://127.0.0.1:'+server.address().port+'/')
  const result=await page.evaluate(v=>window.pixels(v),{name,every:+opt.every,from:+opt.from,only:opt.only,cpu:opt.cpu,plain:opt['plain-fonts']})
  console.log(JSON.stringify(result))
}finally{await browser.close();server.close()}
