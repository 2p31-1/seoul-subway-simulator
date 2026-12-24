import type {Batch} from '../geometry.ts'

// Glazed screen around the stairs down from the Banwol platforms. The dado is
// cream with aqua sheets let in, panes in mint frames stand on it (photographs
// 19358, 24351 and 35080). Heights are estimates against the 2.1 m doors.
export const screened=(line:string,id:string)=>line==='K4'&&id==='447'
export function wellScreen(b:Batch,d:number,x:number,f:number){
  const cream=0xe2dcc4,aqua=0x7fc9c0,mint=0x7bb3a3,bays=5,pitch=14/bays,sill=f+1.02,mid=f+1.98,head=f+2.72
  const pane=(at:number,q:number,along:boolean,l:number)=>{
    const w=(t:number)=>along?t:l,run=(t:number)=>along?l:t
    b.box('glass',at,q,(sill+mid)/2,w(.02),mid-sill-.06,run(.02),0xb9cfcf)
    // The upper row is frosted.
    b.box('base',at,q,(mid+head)/2,w(.024),head-mid-.06,run(.024),0xcfdcdb)
  }
  for(const s of [-1,1]){
    const q=x+s*1.09
    b.box('base',d,q,(f+sill)/2,.14,sill-f,14.1,cream)
    b.box('granite',d,q,f+.05,.17,.1,14.1,0x8f8d86)
    for(const h of [sill+.025,mid,head])b.box('paint',d,q,h,.09,.055,14.1,mint)
    for(let i=0;i<=bays;i++)b.box('paint',d-7+i*pitch,q,(sill+head)/2,.1,head-sill,.1,mint)
    for(let i=0;i<bays;i++){
      const at=d-7+(i+.5)*pitch
      b.box('paint',at,q,f+.56,.156,.66,pitch-.5,aqua)
      pane(at,q,true,pitch-.1)
    }
    b.pipe('steel',d-6.9,d+6.9,q-s*.13,f+.9,.034,0xd9dfe1)
  }
  // The same screen closes the end above the foot of the flight.
  b.box('base',d+7,x,(f+sill)/2,2.24,sill-f,.14,cream)
  for(const h of [sill+.025,mid,head])b.box('paint',d+7,x,h,2.24,.055,.09,mint)
  pane(d+7,x,false,2.06)
}
