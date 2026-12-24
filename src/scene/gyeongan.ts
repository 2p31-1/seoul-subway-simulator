// Gyeongancheon beside the EverLine viaduct between the Yongin market and
// Jeondae. The centre line follows OSM way 160461741. The satellite cover
// has 16 m cells and reads most of this reach as riverside trees.
import * as T from 'three'
import {smoothstep} from '../lines.ts'
import type {Cover} from '../seoul/cover.ts'

type XY=[number,number]
const line:XY[]=[
  [20532,36866],[20504,36809],[20493,36760],[20487,36598],[20482,36451],[20533,36373],
  [20571,36315],[20643,36213],[20670,36131],[20689,36113],[20697,36085],[20696,36060],
  [20694,35967],[20727,35893],[20786,35792],[20870,35617],[20892,35473],[20912,35294],
  [20934,35171],[21014,35045],[21126,34920],[21255,34815],[21314,34661],[21296,34466],
  [21230,34133],[21223,34109],[21170,33937],[21074,33704],[20963,33537],[20958,33529],
  [20904,33424],[20859,33382],[20707,33183],[20631,33049],[20590,32921],[20577,32788],
  [20594,32715],[20659,32664],[20762,32527],[20831,32439],[20838,32430],[20998,32238],
  [21160,32095],[21314,31964],[21452,31873],[21632,31831],[21807,31825],[21977,31804],
  [22117,31781],[22154,31764],[22202,31741],[22282,31632]
]
// Water stage by distance along the centre line. It stays at or below the
// valley floor of the 64 m elevation raster and never rises downstream.
const stages:XY[]=[[0,86.4],[280,85.6],[425,85],[800,80.4],[1170,79.9],[1750,78.8],[2300,77.4],
  [2465,76.2],[2915,74.7],[3850,73.6],[4320,70.6],[4850,69.6],[5970,68.4],[6340,66.5],[6900,66]]
/** Half the width of the water, about 42 m between the photographed banks. */
export const gyeonganHalf=21
const apron=10,reach=64
const start=[0]
for(let i=1;i<line.length;i++)start.push(start[i-1]+Math.hypot(line[i][0]-line[i-1][0],line[i][1]-line[i-1][1]))
const west=Math.min(...line.map(p=>p[0]))-reach,east=Math.max(...line.map(p=>p[0]))+reach
const north=Math.min(...line.map(p=>p[1]))-reach,south=Math.max(...line.map(p=>p[1]))+reach

function stage(s:number){
  let i=1
  while(i<stages.length-1&&stages[i][0]<s)i++
  const [a,h]=stages[i-1],[b,k]=stages[i]
  return h+(k-h)*Math.max(0,Math.min(1,(s-a)/(b-a)))
}
/** Distance from the centre line and the water stage at the nearest point. */
export function gyeongan(x:number,z:number){
  if(x<west||x>east||z<north||z>south)return
  let best=reach*reach,s=-1
  for(let i=1;i<line.length;i++){
    const [a,b]=line[i-1],u=line[i][0]-a,v=line[i][1]-b
    const t=Math.max(0,Math.min(1,((x-a)*u+(z-b)*v)/(u*u+v*v)))
    const r=(x-a-u*t)**2+(z-b-v*t)**2
    if(r<best){best=r;s=start[i-1]+t*(start[i]-start[i-1])}
  }
  return s<0?undefined:{away:Math.sqrt(best),stage:stage(s)}
}
// The channel has to survive a 32 m terrain mesh. Its bed is deep enough at
// the nearest vertices for the two shores to fall at the mapped width.
export function gyeonganBed(x:number,z:number,h:number){
  const p=gyeongan(x,z)
  if(!p)return h
  const shore=p.away-gyeonganHalf
  const bed=p.stage+Math.max(-3,.2*shore)
  return bed+(Math.max(h,p.stage+.5)-bed)*smoothstep(30,reach,p.away)
}
/** Copies of the land cover with the channel, and of its ground colours. */
export function gyeonganCover(tiles:Cover,shore:Cover){
  const wet={...tiles},ground={...shore}
  const set=(to:Cover,from:Cover,k:string,id:number,type:number)=>{
    if(to[k]===from[k])to[k]=from[k].slice()
    to[k][id]=type
  }
  for(let z=Math.floor(north/16)*16+8;z<south;z+=16)for(let x=Math.floor(west/16)*16+8;x<east;x+=16){
    const u=Math.floor(x/4096),v=Math.floor(z/4096),k=u+','+v
    if(!tiles[k])continue
    const p=gyeongan(x,z)
    if(!p)continue
    const id=(z-v*4096-8)*16+(x-u*4096-8)/16,type=tiles[k][id]
    // Mown banks line the water. Stray water cells further out are grass too.
    if(p.away>=gyeonganHalf+18&&type!==1)continue
    set(wet,tiles,k,id,p.away<gyeonganHalf?1:4)
    set(ground,shore,k,id,4)
  }
  return {wet,ground}
}
export function gyeonganWater(material:T.Material){
  const position:number[]=[],index:number[]=[]
  line.forEach(([x,z],i)=>{
    const [a,b]=line[Math.max(0,i-1)],[c,d]=line[Math.min(line.length-1,i+1)]
    const l=Math.hypot(c-a,d-b),r=gyeonganHalf+apron
    for(const side of [-1,1])position.push(x-side*r*(d-b)/l,stage(start[i]),z+side*r*(c-a)/l)
    if(i)index.push(2*i-2,2*i-1,2*i,2*i-1,2*i+1,2*i)
  })
  const geometry=new T.BufferGeometry()
  geometry.setAttribute('position',new T.Float32BufferAttribute(position,3))
  geometry.setIndex(index);geometry.computeVertexNormals()
  const water=new T.Mesh(geometry,material)
  water.name='Gyeongancheon'
  return water
}
