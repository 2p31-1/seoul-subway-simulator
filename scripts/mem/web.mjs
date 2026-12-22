// 웹 장면이 쥔 WebGL 텍스처와 버퍼의 크기를 센다. 역에 선 때와 출발해 달리는 동안의 최대를 낸다. 화면은 띄우지 않는다.
// node scripts/mem/web.mjs 결과.json [계통 역 방향 거리]      기준 서버는 PARITY_WEB(기본 http://127.0.0.1:5390)이다.
// 텍스처는 화소 형식과 밉 단계로 셈한 크기다. 렌더버퍼와 드라이버가 따로 쓰는 메모리는 들어 있지 않다.
import {writeFile,mkdtemp,rm} from 'node:fs/promises'
import {tmpdir} from 'node:os'
import {join} from 'node:path'
import {captureWeb,openBrowser} from '../parity/web.mjs'
import {loadPoses} from '../parity/poses.mjs'

const [out,route='K2',station='당산',dir='1',metres='250']=process.argv.slice(2)
if(!out){console.error('결과 파일이 필요합니다.');process.exit(2)}
const base=(await loadPoses()).find(p=>p.id==='cab-k3-oksu')
const pose={...base,id:'memory',route,station,dir:+dir,offset:0,speed:0,view:'cab'}

function count(){
  const G=WebGL2RenderingContext.prototype,sizes=new Map(),bound=new WeakMap()
  const bytes={[0x8058]:4,[0x8C43]:4,[0x8229]:1,[0x822B]:2,[0x881A]:8,[0x8814]:16,[0x822E]:4,[0x822D]:2,[0x822F]:4,[0x8C3A]:4,[0x81A6]:4,[0x8CAC]:4,[0x88F0]:4,[0x81A5]:2,[0x1908]:4}
  const wrap=(name,f)=>{const old=G[name];G[name]=function(...a){const r=old.apply(this,a);f(this,a,r);return r}}
  const state=g=>bound.get(g)??(bound.set(g,{unit:0,t:{},b:{}}),bound.get(g))
  const face=t=>t>=0x8515&&t<=0x851A?0x8513:t
  wrap('activeTexture',(g,[u])=>{state(g).unit=u})
  wrap('bindTexture',(g,[t,x])=>{state(g).t[state(g).unit+':'+t]=x})
  wrap('bindBuffer',(g,[t,x])=>{state(g).b[t]=x})
  const texture=(g,t)=>state(g).t[state(g).unit+':'+face(t)]
  const put=(x,key,kind,n,name)=>{if(!x)return;const s=sizes.get(x)??{kind,name,parts:{}};s.parts[key]=n;s.name=name??s.name;sizes.set(x,s)}
  const full=(w,h,l,d,f)=>{let n=0;for(let i=0;i<l;i++)n+=Math.max(1,w>>i)*Math.max(1,h>>i);return n*d*(bytes[f]??4)}
  wrap('texStorage2D',(g,[t,l,f,w,h])=>put(texture(g,t),'all','texture',full(w,h,l,t===0x8513?6:1,f),`${w}x${h} 밉${l} ${f.toString(16)}`))
  wrap('texStorage3D',(g,[t,l,f,w,h,d])=>put(texture(g,t),'all','texture',full(w,h,l,d,f),`${w}x${h}x${d} 밉${l} ${f.toString(16)}`))
  wrap('texImage2D',(g,a)=>{
    const [t,l,f]=a,s=a.length>6?{width:a[3],height:a[4]}:a[5]
    put(texture(g,t),t+':'+l,'texture',full(s.width,s.height,1,1,f),l?undefined:`${s.width}x${s.height} ${f.toString(16)}`)
  })
  wrap('generateMipmap',(g,[t])=>{const s=sizes.get(texture(g,t));if(s&&!s.parts.all)s.parts.mips=(s.parts[t+':0']??0)/3})
  wrap('bufferData',(g,[t,d])=>put(state(g).b[t],'all','buffer',typeof d==='number'?d:d?.byteLength??0,''))
  wrap('deleteTexture',(g,[x])=>sizes.delete(x))
  wrap('deleteBuffer',(g,[x])=>sizes.delete(x))
  window.__memory=list=>{
    const r={texture:0,textures:0,buffer:0,buffers:0},kinds={}
    for(const {kind,name,parts} of sizes.values()){
      const n=Object.values(parts).reduce((a,b)=>a+b,0)
      r[kind]+=n;r[kind+'s']++
      if(list&&kind==='texture'){const k=kinds[name]??=[0,0];k[0]++;k[1]+=n}
    }
    return list?{...r,kinds}:r
  }
}

const folder=await mkdtemp(join(tmpdir(),'memory-')),browser=await openBrowser()
let result
const counting={newContext:async o=>{
  const context=await browser.newContext(o),open=context.newPage.bind(context)
  await context.addInitScript(count)
  context.newPage=async()=>{
    const page=await open(),shoot=page.screenshot.bind(page)
    // captureWeb이 포즈를 놓고 사진을 찍으려는 순간에 대신 달린다.
    page.screenshot=async o=>{
      result=await page.evaluate(async metres=>{
        const {sim:s,world:w}=window.__parity,from=s.position,rows=[]
        const still=window.__memory(true),info={...w.renderer.info.memory,calls:w.renderer.info.render.calls}
        for(let k=0;k<=metres;k+=.5){
          s.position=from+k;s.elapsed+=1/20
          w.render(1e7+k*100,0)
          if(k%5===0)rows.push([k,window.__memory()])
          await new Promise(r=>requestAnimationFrame(r))
        }
        return {still,info,rows,last:window.__memory(true)}
      },+metres)
      return shoot(o)
    }
    return page
  }
  return context
}}
try{
  const {errors}=await captureWeb(counting,pose,join(folder,'last.jpg'),(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,''))
  if(errors?.length)console.error(errors.join('\n'))
}finally{await browser.close();await rm(folder,{recursive:true,force:true})}
await writeFile(out,JSON.stringify(result))
const mb=n=>(n/1e6).toFixed(1),line=(name,r)=>console.log(`| ${name} | ${mb(r.texture)} (${r.textures}) | ${mb(r.buffer)} (${r.buffers}) |`)
console.log(`| ${route} ${station} MB(개) | 텍스처 | 버퍼 |\n|---|---:|---:|`)
line('정차',result.still);line('주행 최대',result.rows.map(r=>r[1]).reduce((a,b)=>b.texture+b.buffer>a.texture+a.buffer?b:a));line('마지막',result.last)
