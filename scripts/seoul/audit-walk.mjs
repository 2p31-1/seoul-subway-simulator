// 모든 역에서 걷기 시점이 되는지 실제 형상 위에서 확인한다.
//   node scripts/seoul/audit-walk.mjs K2 K4 [--only 한양대,뚝섬] [--part 0/4]
// 역마다 한 줄: 승강장에 서는지, 승강장에서 나가는 계단 끝까지 걸어갈 수 있는지,
// 거리의 출구로 들어가 승강장에 닿고 다시 나올 수 있는지.
import {parseArgs} from 'node:util'
import entrances from '../../native/metal/src/port/data/subway-entrances.json' with {type:'json'}
import db from '../../native/assets/data/seoul.json' with {type:'json'}
import {departure} from '../../src/seoul/network.ts'
import {run} from './walk-host.mjs'

const {values:o,positionals:routes}=parseArgs({allowPositionals:true,options:{only:{type:'string'},part:{type:'string',default:'0/1'},show:{type:'boolean'}}})
const [part,parts]=o.part.split('/').map(Number)
for(const route of routes){
  const list=await run({route,station:departure(db,route,0,1).plan.line.stops[0].name,view:'cab',id:'walk'},async({host,w,f,c,settle,input})=>{
    // 먼 건물과 강, 반사는 걷는 데 쓰이지 않는다.
    w.city.distanceBlocks=()=>{}
    w.rivers.reflect=()=>{}
    const Solids=w.flight.person.world.solids.constructor,person=f.person,world=person.world,out=[]
    const settleHere=async()=>{
      for(let i=0,quiet=0;i<900&&quiet<2;i++){
        await new Promise(r=>setTimeout(r,0));w.advance()
        quiet=w.surrounded()?quiet+1:0
      }
    }
    let cache=new Map()
    const near=(x,y,z)=>{
      const k=[x,y,z].map(v=>Math.round(v/4)).join()
      let s=cache.get(k)
      if(!s){
        const at=k.split(',').map(v=>v*4)
        cache.set(k,s=new Solids());s.gather(...at,1,()=>world.shells())
      }
      return s
    }
    /** 그 자리에 설 수 있으면 바닥 높이. */
    const stand=(x,y,z,up=.6)=>{
      const own=world.solids;world.solids=near(x,y,z)
      const floor=person.floor(x,z,y+up)
      const ok=floor>=y-.6&&!world.solids.touch(x,z,floor+.6,floor+1.8,.219)&&!person.buried(x,z,floor)
      world.solids=own
      return ok?floor:undefined
    }
    const push=(q,v)=>{
      let i=q.length;q.push(v)
      for(let up;i&&q[up=i-1>>1][0]>v[0];i=up){q[i]=q[up];q[up]=v}
    }
    const pop=q=>{
      const top=q[0],v=q.pop()
      if(q.length)for(let i=0,k;;i=k){
        k=2*i+1;if(k+1<q.length&&q[k+1][0]<q[k][0])k++
        if(k>=q.length||q[k][0]>=v[0]){q[i]=v;break}
        q[i]=q[k]
      }
      return top
    }
    const footing=(x,y,z,drop)=>{
      const own=world.solids;world.solids=near(x,y,z)
      const floor=person.floor(x,z,y+.6),ok=floor>=y-drop&&!world.solids.touch(x,z,floor+.6,floor+1.8,.219)&&!person.buried(x,z,floor)
      world.solids=own
      return ok?floor:undefined
    }
    const brink=(x,y,z)=>{
      const own=world.solids;world.solids=near(x,y,z)
      const fall=person.brink(x,y,z)
      world.solids=own
      return fall
    }
    /** 벽에 스치면 미끄러진 자리 */
    const slide=(x,y,z)=>{
      const own=world.solids,{feet,grounded}=person
      world.solids=near(x,y,z);person.feet=y;person.grounded=true
      const to=person.push(x,z)
      world.solids=own;person.feet=feet;person.grounded=grounded
      return to&&Math.abs(to[0]-x)<.3&&Math.abs(to[1]-z)<.3?to:undefined
    }
    /** 사람이 걷는 규칙으로 목표까지 길을 찾는다. 닿으면 0, 아니면 가장 가까이 간 거리. */
    const walk=(from,to)=>{
      const y=stand(...from)
      if(y===undefined)return {left:-1}
      const step=.4,open=[[0,from[0],y,from[2]]],seen=new Set([from[0]+','+from[2]+','+Math.round(y)]);let left=Infinity,best
      for(let n=0;open.length&&n<20000;n++){
        const [,x,h,z]=pop(open)
        const d=Math.hypot(x-to[0],z-to[2],(h-to[1])*2)
        if(d<left){left=d;best=[x,h,z]}
        // 계단 위에 대합실이 있으면 끝에서 바로 거리로 나가지 않는다.
        if(d<.6)return {left:0,n,at:+h.toFixed(1)}
        if(d<45){
          const near=Math.hypot(to[0]-x,to[2]-z)||1,wish={x:(to[0]-x)/near*4.3,z:(to[2]-z)/near*4.3}
          const through=w.passages.through({eye:{x,z},feet:h,wish,footing,brink,stuck:slide(x+wish.x*.1,h,z+wish.z*.1)?0:1},()=>true)
          if(through)return {left:0,n,at:+h.toFixed(1),through}
        }
        for(const [u,v] of [[step,0],[-step,0],[0,step],[0,-step]]){
          const to=slide(x+u,h,z+v)
          if(!to)continue
          const [a,b]=to,g=stand(a,h,b)
          if(g===undefined)continue
          const k=Math.round((a-from[0])/step)+','+Math.round((b-from[2])/step)+','+Math.round(g)
          if(seen.has(k))continue
          seen.add(k);push(open,[Math.hypot(a-to[0],b-to[2],(g-to[1])*2),a,g,b])
        }
      }
      return {left:+left.toFixed(1),best:best?.map(v=>+v.toFixed(1)),n:seen.size}
    }
    const entries=input.entrances
    for(const st of c.stations){
      if(input.only&&!input.only.includes(st.stop.name)||st.index%input.parts!==input.part)continue
      const t0=performance.now(),r={route:c.line.code,station:st.stop.name,tunnel:c.tunnel(st.d),at:+st.d.toFixed(0)}
      host.sim.position=Math.max(0,st.d);w.mode='free';w.core=-999
      f.reset('free',st.d)
      await settleHere();cache=new Map();r.built=Math.round(performance.now()-t0)
      f.unsettled=true
      for(let i=0;i<45;i++){w.mode=f.move('free',1/60,()=>false);f.update('free',st.d)}
      const p=f.position,d=f.distance,feet=[p.x,person.feet,p.z]
      r.stand=+(person.feet-c.frame(d).y-c.line.train.floor).toFixed(2);r.grounded=person.grounded
      const exits=w.passages.stairs(st);r.stairs=exits.length
      r.reach=exits.map(e=>{const q=c.place(e.endD,e.endX,e.endY);return walk(feet,[q.x,q.y,q.z])})
      // 못 간 계단 둘레의 바닥. 글자는 0.4 m, 가로는 선로 방향, 숫자는 계단 끝에서 잰 높이(m).
      if(input.show)exits.forEach((e,i)=>{
        if(!r.reach[i].left)return
        const lines=[],mid=(e.d+e.endD)/2,half=Math.abs(e.endD-e.d)/2+7,[bx,,bz]=r.reach[i].best??[0,0,0]
        for(let l=e.x-5;l<=e.x+5;l+=.4){
          let line=''
          for(let d=mid-half;d<=mid+half;d+=.4){
            const q=c.place(d,l,e.y),t=Math.min(1,Math.max(0,(d-e.d)/(e.endD-e.d))),y=q.y+(e.endY-e.y)*t
            const own=world.solids;world.solids=near(q.x,y,q.z)
            const floor=person.floor(q.x,q.z,y+.7),hit=world.solids.touch(q.x,q.z,floor+.6,floor+1.8,.219),dark=person.buried(q.x,q.z,floor);world.solids=own
            const rise=Math.round(floor-c.place(e.endD,e.endX,e.endY).y)
            line+=Math.hypot(q.x-bx,q.z-bz)<.3?'@':!Number.isFinite(floor)?' ':hit?'#':dark?'x':Math.abs(rise)>9?'~':Math.abs(rise)
          }
          lines.push(line)
        }
        (r.map??=[]).push(JSON.stringify(e),...lines)
      })
      const mine=entries.filter(e=>e.station===st.stop.name&&w.passages.near(st,e));r.exits=mine.length
      for(const v of r.reach)delete v.through
      r.bad=[];r.missing=0
      const come=async to=>{
        f.arrive(to);w.mode='free';w.core=-999
        await settleHere()
        for(let i=0;i<45;i++){w.mode=f.move('free',1/60,()=>false);f.update('free',st.d)}
        return person.grounded&&Math.hypot(p.x-to.x,p.z-to.z)<17&&stand(p.x,person.feet,p.z)!==undefined
      }
      const land=w.city.land,levels=(land,{x,z,width:w,length:l,yaw})=>{
        if(land.onTrack(x,z,w,l,-yaw))return false
        const s=Math.sin(yaw),c=Math.cos(yaw),g=[land.ground(x,z)]
        for(const u of [.13-w/2,w/2-.13])for(const v of [-l/2,l/2])g.push(land.ground(x+c*u+s*v,z-s*u+c*v))
        return Math.max(...g)-Math.min(...g)<=2.5
      }
      for(const e of mine){
        // 걸을 수 없는 자리라 모델도 만들지 않는 출구
        if(!levels(land,e)){r.missing++;continue}
        const out=w.passages.street(e,st.d,land)
        if(!await come(out)){r.bad.push([e.exit??e.node,'street']);continue}
        const s=Math.sin(e.yaw),k=Math.cos(e.yaw),v=2.6-e.length/2
        /** 실제 조작으로 목표를 보며 앞으로 걷는다. 다른 곳으로 이어지면 참. */
        const toward=(x,z,seconds)=>{
          for(let i=0;i<seconds*60;i++){
            person.yaw=Math.atan2(p.x-x,p.z-z)
            w.moveFlight(1/60,key=>key==='forward');f.update(w.mode,st.d)
            if(f.unsettled)return true
          }
        }
        const go={left:toward(e.x+s*v,e.z+k*v,3)?0:Math.hypot(e.x+s*v-p.x,e.z+k*v-p.z)}
        if(go.left&&input.show){
          (r.map??=[]).push('출구 '+e.exit+' 앞에서 안쪽으로, 가로 0.2 m, 세로 0.4 m')
          for(let v=-e.length/2-4;v<e.length/2;v+=.4){
            let line=(v+e.length/2).toFixed(1).padStart(5)+' '
            for(let u=-3.4;u<=3.4;u+=.2){
              const x=e.x+k*u+s*v,z=e.z-s*u+k*v,y=land.ground(e.x,e.z)
              const own=world.solids;world.solids=near(x,y,z)
              const floor=person.floor(x,z,y+1.2),hit=world.solids.touch(x,z,floor+.6,floor+1.8,.219),dark=person.buried(x,z,floor);world.solids=own
              const n=Math.round((floor-y)*10)
              line+=Math.hypot(x-p.x,z-p.z)<.11?'@':hit?'#':dark?'x':n<0?'-':n>9?'^':n
            }
            r.map.push(line)
          }
        }
        if(go.left){r.bad.push([e.exit??e.node,'mouth',+go.left.toFixed(1)]);continue}
        await settleHere()
        for(let i=0;i<45;i++){w.moveFlight(1/60,()=>false);f.update(w.mode,st.d)}
        if(!person.grounded||stand(p.x,person.feet,p.z)===undefined){r.bad.push([e.exit??e.node,'arrive']);continue}
        r.inside=+(person.feet-c.frame(f.distance).y).toFixed(1)
        // 돌아서서 나간다. 들어온 출구 앞으로 나와야 한다.
        const {way}=w.passages.inside(st,e),far=way&&Math.hypot(way[1].x-way[0].x,way[1].z-way[0].z)/20
        // 거리와 승강장이 가까우면 새로 지을 것이 없어 옮겨 간 표시가 나지 않으니 자리로도 본다.
        const left=way&&(toward(way[1].x+(way[1].x-way[0].x)/far,way[1].z+(way[1].z-way[0].z)/far,8)||Math.hypot(p.x-way[1].x,p.z-way[1].z)>6)
        if(way&&(!left||Math.hypot(p.x-e.x,p.z-e.z)>14))r.bad.push([e.exit??e.node,'out'])
      }
      r.ms=Math.round(performance.now()-t0)
      out.push(r)
    }
    return out
  },{entrances,show:o.show,only:o.only?.split(','),part,parts})
  for(const r of list){const {map,...rest}=r;console.log(JSON.stringify(rest));if(map)console.log(map.join('\n'))}
}
