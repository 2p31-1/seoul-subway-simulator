import type {Batch} from '../geometry.ts'
import type {Site} from './exit-form.ts'

// Exit 2 of Jinjeop: a free glass roof on a triangular net of white tubes
// over the stairs, carried by columns that fork like trees, with the lift
// house at its low end (#23525, #23791, #29573, #31451). The size, the
// height and the places of the columns are estimates.
const middle=[-1,1.2] as const,half=[11,8.4] as const,pitch=2.3,white=0xe9ebe8
/** Low beside the lift house, high towards the road, where the edge bends down. */
export function shellHeight(u:number,v:number){
  const q=Math.min(1,Math.max(0,(1-(u-middle[0])/half[0])/2)),k=(v-middle[1])/half[1]
  return 3.35+2.2*Math.sin(Math.min(1,q/.72)*Math.PI/2)-1.35*Math.max(0,(q-.72)/.28)**2-.55*k*k
}
export const shellTrunks=[[-5.4,-3.6],[-5.8,4.9],[3.9,-4.1],[4.1,6.2]] as const

/** Whether something of this radius would stand below the roof or in the lift house. */
export const underShell=(u:number,v:number,radius:number)=>
  Math.hypot((u-middle[0])/(half[0]+radius),(v-middle[1])/(half[1]+radius))<1||Math.abs(u-11.4)<2.2+radius&&Math.abs(v-1.6)<2.9+radius

type Node={u:number,v:number,rim:boolean}
/** Corners and triangles of the net. The outer corners lie on the edge. */
export function shellNet(){
  const nodes=new Map<string,Node>(),faces:[Node,Node,Node][]=[],rise=pitch*Math.sqrt(3)/2
  const far=(u:number,v:number)=>Math.hypot((u-middle[0])/half[0],(v-middle[1])/half[1])
  const node=(i:number,j:number)=>{
    const id=i+','+j
    let n=nodes.get(id)
    if(!n){
      const u=middle[0]+(i+j/2)*pitch,v=middle[1]+j*rise,r=far(u,v)
      n=r<.93?{u,v,rim:false}:{u:middle[0]+(u-middle[0])/r,v:middle[1]+(v-middle[1])/r,rim:true}
      nodes.set(id,n)
    }
    return n
  }
  for(let j=-6;j<6;j++)for(let i=-10;i<10;i++)for(const t of [[node(i,j),node(i+1,j),node(i,j+1)],[node(i+1,j),node(i+1,j+1),node(i,j+1)]] as [Node,Node,Node][])
    if(t.some(n=>!n.rim))faces.push(t)
  return faces
}
export function shellRoof(b:Batch,s:Site){
  const {point}=s,at=(n:Node,up=0)=>point(n.u,shellHeight(n.u,n.v)+up,n.v)
  const edges=new Map<string,[Node,Node,number]>(),names=new Map<Node,number>()
  const name=(n:Node)=>{if(!names.has(n))names.set(n,names.size);return names.get(n)!}
  for(const [p,q,r] of shellNet()){
    // The fourth corner lies in the middle of one side.
    b.quad('glass',at(p,.09),at(q,.09),at(q,.09).lerp(at(r,.09),.5),at(r,.09),0x9cc6d6)
    for(const [m,n] of [[p,q],[q,r],[r,p]] as const){
      const id=[name(m),name(n)].sort((x,y)=>x-y).join(),old=edges.get(id)
      edges.set(id,[m,n,(old?.[2]??0)+1])
    }
  }
  // Tubes of the net, and a stout one along the edge.
  for(const [m,n,faces] of edges.values())b.rod('paint',at(m),at(n),faces===1?.15:.07,white)
  for(const [u,v] of shellTrunks){
    const foot=s.ground(u,v)-.3,head=2.05
    b.rod('paint',point(u,foot,v),point(u,head,v),.17,white)
    b.rod('steel',point(u,foot,v),point(u,foot+.62,v),.23,0x9aa0a0)
    for(let i=0;i<4;i++){
      const t=Math.PI*(i+.5)/2,x=u+Math.cos(t)*1.9,z=v+Math.sin(t)*1.9
      b.rod('paint',point(u,head-.08,v),point(x,shellHeight(x,z)-.03,z),.1,white)
    }
  }
  liftHouse(s)
}
function liftHouse({box,ground}:Site){
  const u=11.4,v=1.6,base=ground(u,v)-.4,top=5.1,mid=(base+top)/2,tall=top-base
  box('wall-panel',u,mid,v,4,tall,5.4,0xd6d2c8)
  // Navy glass on the side of the stairs and round the door.
  box('base',u-2.02,2.3,v,.05,3.9,4.6,0x1c3a63);box('glass',u-2.06,2.3,v,.03,3.9,4.6,0x7fa6cf)
  box('base',u-.6,2.3,v-2.72,2.6,3.9,.05,0x1c3a63);box('glass',u-.6,2.3,v-2.76,2.6,3.9,.03,0x7fa6cf)
  for(const k of [-1,0,1]){
    box('steel',u-2.08,2.3,v+k*1.5,.05,3.9,.06,0x6b7f92)
    box('steel',u-.6+k*.86,2.3,v-2.78,.06,3.9,.05,0x6b7f92)
  }
  for(const h of [1.35,2.65])box('steel',u-2.08,h,v,.05,.05,4.6,0x6b7f92)
  box('steel',u-.6,1.2,v-2.8,1.1,2.4,.06,0xb9bfc1)
  box('base',u,top+.05,v,4.14,.12,5.54,0xb5b2a9)
}
