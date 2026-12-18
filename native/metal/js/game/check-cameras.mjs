// Compare the camera of every pose with the one measured in the browser.
// node native/metal/js/game/check-cameras.mjs <parity output>/web-cache [pose]
import {readFileSync,readdirSync} from 'node:fs'
import {launch} from './harness.mjs'
import {loadPoses} from '../../../../scripts/parity/poses.mjs'

const [cache,...only]=process.argv.slice(2)
if(!cache)throw Error('웹 카메라 자료 폴더가 필요합니다.')
// The browser capture places the train with this function. Its own text is
// used so that both sides always apply the same steps.
const source=readFileSync(new URL('../../../../scripts/parity/web.mjs',import.meta.url),'utf8')
const arrange=source.match(/^function arrange\(p\)\{[\s\S]*?^\}/m)[0]
const files=readdirSync(cache).filter(f=>f.endsWith('.json'))
const distance=(a,b)=>Math.hypot(...a.map((v,i)=>v-b[i]))
let checked=0,failed=0
for(const pose of await loadPoses()){
  if(only.length&&!only.includes(pose.id))continue
  const file=files.find(f=>f.startsWith(pose.id+'-')&&/^[\da-f]{12}\.json$/.test(f.slice(pose.id.length+1)))
  const want=file&&JSON.parse(readFileSync(cache+'/'+file)).camera
  if(!want)continue
  const app=await launch({date:pose.date+'T12:00:00+09:00',
    query:'?'+new URLSearchParams({route:pose.route,station:pose.from.name,dir:String(pose.dir)}),
    prefs:{muted:true,quality:'high',time:pose.time,weather:pose.weather,shake:false}})
  app.game.resize(...pose.size)
  app.game.set('#station',String(pose.from.index))
  const button=app.$(`#direction [data-dir="${pose.dir}"]`)
  if(button.getAttribute('aria-pressed')!=='true')await app.click(`#direction [data-dir="${pose.dir}"]`)
  await app.start()
  app.context.__parity=app.game.current
  app.context.pose=structuredClone(pose)
  const eye=app.evaluate(`(()=>{(${arrange})(pose);const w=__parity.world;w.render();w.camera.updateMatrixWorld()
    const e=w.camera.matrixWorld.elements;return [[e[12],e[13],e[14]],[-e[8],-e[9],-e[10]],w.camera.fov,w.camera.near]})()`)
  const move=distance(eye[0],want.eye),turn=distance(eye[1],want.forward)*180/Math.PI
  const ok=move<1e-3&&turn<1e-3&&Math.abs(eye[2]-want.fov)<1e-6
  // Detached cameras also depend on the terrain, which is not loaded here.
  const aerial=['drone','free','glide'].includes(pose.view)
  checked++
  if(!ok&&!aerial)failed++
  if(!ok)console.log(pose.id,move.toFixed(4)+' m',turn.toFixed(4)+'°','fov',eye[2],want.fov,aerial?'(지형 높이 제외)':'')
}
console.log(checked+'개 확인, 실패 '+failed)
if(failed||!checked)process.exitCode=1
