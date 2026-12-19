// 웹 장면이 갱구를 지나는 동안 프레임마다 새로 만든 셰이더 프로그램과 걸린 시간을 센다. 화면은 띄우지 않는다.
// node scripts/perf/web-portal.mjs 결과.json [계통 역 방향 시작오프셋 거리]
// 기준 서버는 PARITY_WEB(기본 http://127.0.0.1:5390)이다.
import {writeFile,mkdtemp,rm} from 'node:fs/promises'
import {tmpdir,loadavg} from 'node:os'
import {join} from 'node:path'
import {captureWeb,openBrowser} from '../parity/web.mjs'
import {loadPoses} from '../parity/poses.mjs'

const [out,route='K1',station='서울역',dir='1',offset='150',metres='300']=process.argv.slice(2)
if(!out){console.error('결과 파일이 필요합니다.');process.exit(2)}
const base=(await loadPoses()).find(p=>p.id==='cab-k3-oksu')
const pose={...base,id:'portal',route,station,dir:+dir,offset:+offset,speed:60,view:'cab'}
const folder=await mkdtemp(join(tmpdir(),'portal-')),browser=await openBrowser()
let rows,counts
// captureWeb이 포즈를 놓고 사진을 찍으려는 순간에 대신 달린다.
const riding={newContext:async o=>{
  const context=await browser.newContext(o),open=context.newPage.bind(context)
  context.newPage=async()=>{
    const page=await open(),shoot=page.screenshot.bind(page)
    // 프로그램을 환경맵의 크기로 나눠 센다. 크기는 조각 셰이더의 상수로 들어 있다.
    await page.addInitScript(()=>{window.__sizes=()=>{
      const r=window.__parity.world.renderer,gl=r.getContext(),n={}
      for(const p of r.info.programs){const size=/ENVMAP_SIZE ([\d.]+)/.exec(gl.getShaderSource(p.fragmentShader)??'')?.[1]??'없음';n[size]=(n[size]??0)+1}
      return n
    }})
    // 게임이 스스로 만든 첫 화면 직후. 포즈를 놓기 전이다.
    const wait=page.waitForFunction.bind(page)
    page.waitForFunction=async(...a)=>{
      const r=await wait(...a)
      console.log('기다림 뒤',JSON.stringify(await page.evaluate(()=>window.__parity?.world&&{programs:window.__sizes(),position:window.__parity.sim.position,tunnel:window.__parity.world.course.tunnel(window.__parity.sim.position)})))
      return r
    }
    page.screenshot=async o=>{
      rows=await page.evaluate(async metres=>{
        const {sim:s,world:w}=window.__parity,gl=w.renderer.getContext(),rows=[],pixel=new Uint8Array(4)
        const from=s.position
        const sizes=()=>window.__sizes(),first=sizes()
        for(let k=0;k<metres;k++){
          s.position=from+k;s.elapsed+=1/17
          const start=performance.now()
          w.render(1e7+k*59,0)
          const cpu=performance.now()-start
          // 그리기가 끝날 때까지 기다린다.
          gl.readPixels(0,0,1,1,gl.RGBA,gl.UNSIGNED_BYTE,pixel)
          rows.push([s.position,w.course.tunnel(s.position)?1:0,w.scene.environment?.uuid.slice(0,4),w.renderer.info.programs.length,+cpu.toFixed(1),+(performance.now()-start).toFixed(1)])
          await new Promise(r=>requestAnimationFrame(r))
        }
        return {rows,first,last:sizes()}
      },+metres)
      counts=[rows.first,rows.last];rows=rows.rows
      return shoot(o)
    }
    return page
  }
  return context
}}
try{
  const {errors}=await captureWeb(riding,pose,join(folder,'last.jpg'),(process.env.PARITY_WEB||'http://127.0.0.1:5390').replace(/\/$/,''))
  if(errors?.length)console.error(errors.join('\n'))
}finally{await browser.close();await rm(folder,{recursive:true,force:true})}
await writeFile(out,JSON.stringify({load:loadavg(),counts,columns:['position','tunnel','environment','programs','render_ms','done_ms'],rows}))
let before=rows[0][3]
for(const r of rows){if(r[3]!==before||r[5]>200)console.log(`${(r[0]-rows[0][0]).toFixed(0)} m 터널 ${r[1]} 환경 ${r[2]} 프로그램 ${before}→${r[3]} 렌더 ${r[4]} 완료 ${r[5]} ms`);before=r[3]}
const t=rows.map(r=>r[5]).sort((a,b)=>a-b);console.log('환경맵 크기마다의 프로그램 수, 처음과 끝',JSON.stringify(counts));console.log(`프레임 ${t.length} 중앙값 ${t[t.length>>1]} 최대 ${t.at(-1)} ms, 부하 ${loadavg()[0].toFixed(0)}`)
