import type {Course,Platform} from '../course.ts'
import type {Batch} from './geometry.ts'
import type {Apron} from './openStation.ts'

/** Centres of the two cars missing from today's six-car trains on the
 * eight-car platforms of Line 9. Gimpo Airport has its own gate banks. */
export function spareCars(c:Course,st:Platform):number[]{
  const {count,length}=c.line.train,code=+st.stop.code
  if(!c.line.code.startsWith('K9')||count!==6)return []
  const first=c.halfTrain+length/2
  if(code===901)return [st.d+c.dir*first,st.d+c.dir*(first+length)]
  return code>=903&&code<=930?[st.d-first,st.d+first]:[]
}
export function carCentres(c:Course,st:Platform):number[]{
  const {count,length}=c.line.train
  return [...Array.from({length:count},(_,i)=>st.d+c.halfTrain-(i+.5)*length),...spareCars(c,st)]
}

// The unused ends are closed off with chains (Namuwiki, "서울 지하철 9호선",
// 2026-12-20). Posts and colours are estimates without a photograph. The
// stairs at Gayang are at the platform ends, so the way stays open there.
export function chains(b:Batch,st:Platform,{left,right,fence}:Apron,f:number){
  const c=b.course,spare=spareCars(c,st)
  if(st.stop.code==='907')return
  for(const dir of [-1,1]){
    if(!spare.some(d=>(d-st.d)*dir>0))continue
    // From behind the screen doors to the wall, or across an island.
    const d=st.d+dir*(c.halfTrain+1.3)
    const from=left+(fence<0?.2:.5),to=right-(fence>0?.2:.5)
    // A 5.10 m opening takes exactly three 1.70 m spans. Subtracting
    // track offsets on the far platform can leave a sub-nanometre tail.
    const spans=Math.max(1,Math.ceil((to-from-1e-9)/1.7)),pitch=(to-from)/spans
    for(let i=0;i<=spans;i++){
      const x=from+i*pitch
      b.pole('base',d,x,f+.018,.15,.036,0x3a3d40)
      b.pole('steel',d,x,f+.48,.026,.93,0xc3c6c8)
      b.pole('steel',d,x,f+.955,.036,.03,0xc3c6c8)
      if(i===spans)continue
      for(const h of [.86,.5]){
        const y=(u:number)=>f+h-.4*u*(1-u)
        for(let j=0;j<8;j++)
          b.rod('paint',b.coord(d,x+pitch*j/8,y(j/8)),b.coord(d,x+pitch*(j+1)/8,y((j+1)/8)),.016,j%2?0xe7e4da:0xd9a51f)
      }
    }
  }
}
