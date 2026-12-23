import type {Batch} from '../geometry.ts'
import type {Platform} from '../../course.ts'

// Cheongnyangni, surface platforms. The station building stands on a deck high
// over the tracks, and thick two-tone columns carry it through the flat
// platform ceilings (42002, 42003, 42011, 4223). Heights and the extent of the
// deck are estimates from those photographs.
export const cheongnyangni=(line:string,code:string)=>/^K[cf]/.test(line)&&code==='K117'
/** Underside of the deck above the rail, and its reach either side of the stop. */
export const hallDeck={under:12.3,reach:62}

export function cheongnyangniHall(b:Batch,st:Platform,lo:number,hi:number){
  const {under,reach}=hallDeck,left=lo-2.6,right=hi+2.6,mid=(left+right)/2,w=right-left
  const a=st.d-reach,z=st.d+reach
  b.sweep('base',a,z,[[right,under,.8],[left,under,.8]],0x55534f,2)
  b.sweep('cement',a,z,[[left,under],[left,under+.95],[right,under+.95],[right,under]],0x9a9893,2)
  for(const end of [a,z])b.box('cement',end,mid,under+.47,w,.95,.2,0x9a9893)
  // Deep girders across the tracks, tied by three along them.
  const n=Math.round(2*reach/7.75)
  for(let i=0;i<=n;i++)b.box('base',a+.2+(2*reach-.4)*i/n,mid,under-.34,w-.1,.68,.34,0x3f3e3c)
  for(const t of [.2,.5,.8])b.sweep('base',a,z,[[left+w*t-.16,under],[left+w*t-.16,under-.5,.7],[left+w*t+.16,under-.5,.7],[left+w*t+.16,under]],0x454441,2)
  // Teal glass storeys of the station building above the deck.
  const low=under+.95,high=low+8.4
  b.box('base',st.d,mid,high+.3,w+.5,.6,2*reach+.5,0xd4d6d3)
  const panes=(p:(t:number,y:number)=>ReturnType<Batch['coord']>,count:number)=>{
    b.quad('glass',p(0,low),p(1,low),p(1,high),p(0,high),0x5f9c98)
    for(let i=0;i<=count;i++)b.rod('paint',p(i/count,low),p(i/count,high),.09,0xdfe3e1)
    for(const y of [low+.1,(low+high)/2])b.rod('paint',p(0,y),p(1,y),.12,0xdfe3e1)
  }
  for(const x of [left,right])panes((t,y)=>b.coord(a+(z-a)*t,x,y),Math.round(2*reach/3.9))
  for(const d of [a,z])panes((t,y)=>b.coord(d,left+w*t,y),Math.round(w/3.9))
}
