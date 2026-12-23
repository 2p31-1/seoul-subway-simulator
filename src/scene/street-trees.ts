import * as T from 'three'
import type {Batch} from './geometry.ts'
import type {Clearance} from './clearance.ts'
import type {SeoulLand} from './seoul-land.ts'
import {tree} from './seoul-facades.ts'
import {onStreet} from './street-finish.ts'
import {entrancesNear} from './subway-entrances.ts'

type Verge={
  at:(t:number,q:number,y:number)=>T.Vector3,edge:number,sign:number,side:number,
  from:number,to:number,width:number,yaw:number,lampAt:number,crossingAt:number,
  blocked:(d:number,r:number)=>boolean,seed:()=>number
  /** Subway entrances on the walk. */
  taken?:(x:number,z:number,r:number)=>boolean
}

// A road may run beside a cutting even when its pavement clears the track.
// Check each crown against both the active line and the mapped sidings.
// The same 1.26 factor as SeoulLand.root covers the rotated, bent foliage.
export function streetTreeBase(land:SeoulLand,clearance:Clearance,p:T.Vector3,width:number){
  const {x,z}=p,y=land.ground(x,z),span=1.26*width
  if(Math.abs(y-p.y)>2.1||land.water(x,z)||land.onTrack(x,z,span,span,0))return
  // Keep street trees over deep tunnels where soil is above the clearance.
  if(clearance.floor(x,z,span,span,0)>y)return
  return y
}

// Station centres in seoul.json. Denser rows near these campuses are an
// estimate, not surveyed tree positions. Small lanes retain a clear footway.
const campuses=[
  [5803,1141],[8156,2880],[7547,-3289],[6966,-2563],[7432,-6349],
  [-520,29489],[-9640,-4025],[-29050,12987],[-4817,1040],[-2232,9409]
]
function campus(p:T.Vector3){
  return campuses.some(([x,z])=>(p.x-x)**2+(p.z-z)**2<510**2)
}

// Gangbuk-gu cast iron tree pits with four panels and radial drainage slots.
// https://ecotrail.co.kr/57/?bmode=view&idx=112339077
function ironwork(){
  const pos:number[]=[],rgb:number[]=[],idx:number[]=[]
  const quad=(a:number[],b:number[],c:number[],d:number[],tone:number)=>{
    const tint=new T.Color(tone),k=pos.length/3
    for(const v of [a,b,c,d]){pos.push(...v);rgb.push(tint.r,tint.g,tint.b)}
    idx.push(k,k+2,k+1,k,k+3,k+2)
  }
  const circle=(a:number,r:number,y:number)=>[Math.cos(a)*r,y,Math.sin(a)*r]
  const edge=(a:number)=>circle(a,.47/Math.max(Math.abs(Math.cos(a)),Math.abs(Math.sin(a))),.023)
  quad([-.5,0,-.5],[.5,0,-.5],[.5,0,.5],[-.5,0,.5],0x2b241d)
  // Bevel the frame down to the pavement inside the original pit footprint.
  for(const s of [-1,1]){
    quad([-.5*s,0,-.5*s],[.5*s,0,-.5*s],[.47*s,.023,-.47*s],[-.47*s,.023,-.47*s],0x70716b)
    quad([.5*s,0,-.5*s],[.5*s,0,.5*s],[.47*s,.023,.47*s],[.47*s,.023,-.47*s],0x70716b)
  }
  for(let i=0;i<16;i++){
    // Leave a narrow joint between castings and dish the collar into the soil.
    const a=i*Math.PI/8,b=(i+1)*Math.PI/8-(i%4===3?.035:0)
    quad(edge(a),edge(b),circle(b,.4,.023),circle(a,.4,.023),i%8<4?0x555655:0x515250)
    quad(circle(a,.39,.023),circle(b-.065,.39,.023),circle(b-.065,.242,.023),circle(a,.242,.023),0x464846)
    quad(circle(a,.235,.023),circle(b,.235,.023),circle(b,.18,0),circle(a,.18,0),0x696a63)
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(pos,3))
  g.setAttribute('color',new T.Float32BufferAttribute(rgb,3))
  g.setIndex(idx)
  g.computeVertexNormals()
  return g
}
const grate=ironwork()

// Reuse the two upright broadleaf trees in riverside-trees.png. The bottom
// of the cards is cropped above the printed roots. Three curved planes
// join the solid trunk and fork, leaving the footway visible underneath.
function leaves(taper=[.81,1,1]){
  const xyz:number[]=[],uv:number[]=[],colors:number[]=[],idx:number[]=[],normals:number[]=[]
  for(let i=0;i<3;i++){
    const a=Math.PI*i/3,c=Math.cos(a),s=Math.sin(a)
    for(const [row,v] of [0,.48,1].entries())for(const u of [-1,0,1]){
      const x=u*(i===1?.45:.5)*taper[row],z=x*x*(i===2?-.53:.46)
      xyz.push(c*x-s*z,v+(v===0&&u!==0?.074:0),s*x+c*z)
      normals.push(c*x,.9,s*x)
      uv.push(i===1?.763+u*.207:.263+u*.229,i===1?.578+v*.28:.572+v*.428)
      const light=.53+.66*v
      colors.push(light,light,light*.96)
      if(u!==-1&&v){
        const k=xyz.length/3-1
        idx.push(k-4,k-3,k,k-4,k,k-1)
      }
    }
  }
  const g=new T.BufferGeometry()
  g.setAttribute('position',new T.Float32BufferAttribute(xyz,3))
  g.setAttribute('uv',new T.Float32BufferAttribute(uv,2))
  g.setAttribute('color',new T.Float32BufferAttribute(colors,3))
  g.setAttribute('normal',new T.Float32BufferAttribute(normals,3))
  g.setIndex(idx)
  return g
}
const crown=leaves(),spire=leaves([1,.68,.13])

/** Trees along the wide streets near a station. Metres, all sizes are read by
 * eye against people, buses and lamp posts in the photographs. */
type Kind={height:[number,number],width:[number,number],
  /** Height of the lowest leaves over the pavement. */foot:number,
  shape:T.BufferGeometry,leaf:[number,number],bark:number,trunk:number}
const plain:Kind={height:[7.6,2.8],width:[4.3,.9],foot:3.4,shape:crown,leaf:[0x8a9e76,0xabc19a],bark:0x584c3d,trunk:1}
const campusKind:Kind={height:[8.6,2.6],width:[4.8,.9],foot:3.4,shape:crown,leaf:[0x99ac80,0xa8b56d],bark:0x584c3d,trunk:1}
const kinds:Record<string,Kind>={
  metasequoia:{height:[12.5,3.5],width:[4.2,.8],foot:2.7,shape:spire,leaf:[0x6f8a5c,0x7f9a68],bark:0x6b4c3a,trunk:1.35},
  ginkgo:{height:[8.8,3],width:[3.9,.8],foot:3.2,shape:crown,leaf:[0xa3b566,0xb9c274],bark:0x6a6156,trunk:1.1},
  plane:{height:[10.6,3],width:[5.4,.8],foot:4.1,shape:crown,leaf:[0x8fa36c,0xa2b37e],bark:0x9a9484,trunk:1.6},
  pine:{height:[7,2.4],width:[4,1],foot:4.3,shape:crown,leaf:[0x54694c,0x617657],bark:0x6e4d3b,trunk:.95},
  zelkova:{height:[9.4,2.4],width:[5.8,.7],foot:3.6,shape:crown,leaf:[0x86a068,0x9cb27a],bark:0x5f5245,trunk:1.35}
}
// Only stations whose photographs show the row. See docs/seoul-subway-entrances.md.
const rows:Record<keyof typeof kinds,string[]>={
  metasequoia:['주엽','경마공원','둔촌오륜','새말'],
  ginkgo:['구파발','잠원','쌍문','미아사거리','샛강','가오리','삼양사거리'],
  plane:['신사','혜화','남태령','정부과천청사','수리산','등촌','신목동'],
  pine:['약수','수유','미아'],
  zelkova:['여의도','송산']
}
const planted=new Map(Object.entries(rows).flatMap(([kind,names])=>names.map(n=>[n,kinds[kind]] as const)))
/** The kind of tree on a street: that of the nearest exit within 170 m. */
export function streetTree(x:number,z:number){
  let near=170**2,kind:Kind|undefined
  for(const e of entrancesNear(x,z)){
    const d=(e.x-x)**2+(e.z-z)**2
    if(d<near){near=d;kind=planted.get(e.station)}
  }
  return kind
}
const up=new T.Vector3(0,1,0)
function avenue(b:Batch,p:T.Vector3,o:Verge,d:number,width:number,height:number,kind:Kind){
  const {at,edge,yaw,seed}=o
  if(!b.kit.has('Street grate'))b.kit.set('Street grate',new T.MeshStandardMaterial({vertexColors:true,roughness:.78}))
  const along=at(d+.5,edge,0).sub(at(d-.5,edge,0))
  const across=new T.Vector3(along.z,0,-along.x)
  const matrix=new T.Matrix4().makeBasis(across.multiplyScalar(.93),up,along.multiplyScalar(1.13))
  matrix.setPosition(p)
  b.add(grate,'Street grate',matrix,0xffffff)
  const radius=(.085+width*.013)*kind.trunk,rise=kind.foot-3.4
  const base=p.clone().addScaledVector(up,-.12),fork=p.clone().addScaledVector(up,2.48+rise+seed()*.41)
  const key=b.kit.has('Seoul bark')?'Seoul bark':'base'
  b.rod(key,base,fork,radius,kind.bark)
  b.rod(key,fork,p.clone().addScaledVector(up,4.62+rise),radius*.8,kind.bark)
  for(const sign of [-1,1]){
    const end=p.clone().addScaledVector(along,sign*width*.146).addScaledVector(up,4.21+rise+seed()*.45)
    b.rod(key,fork,end,radius*.49,kind.bark)
  }
  const y=kind.foot+seed()*.26
  matrix.makeRotationY(yaw+seed()*Math.PI)
  matrix.scale(new T.Vector3(width,height-y,width*(kind===plain?.76:.91)))
  matrix.setPosition(p.x,p.y+y,p.z)
  b.add(kind.shape,'Seoul foliage',matrix,kind.leaf[seed()<.5?0:1])
}

export function streetTrees(b:Batch,land:SeoulLand,clearance:Clearance,o:Verge){
  if(!b.kit.has('Seoul foliage'))return
  const {at,edge,side,sign,from,to,seed}=o
  const school=campus(at((from+to)/2,edge,0))
  const urban=side>2&&o.width>=10
  const spacing=urban?(school?7.9:9.1):11.2
  const count=Math.floor((to-from)/spacing)
  if(!count)return
  for(let i=0;i<count;i++){
    const d=from+(i+.5)*(to-from)/count+(seed()-.5)*.94
    if(Math.abs(d-o.lampAt)<2.34||Math.abs(d-o.crossingAt)<4.1||o.blocked(d,2.6))continue
    // At 0.85 m from the kerb the 0.93 m pit leaves the tactile strip
    // (1.475–1.745 m) and the pedestrian side of the walk unobstructed.
    const p=at(d,edge+sign*(urban?.85:side+.85),urban?.146:0)
    if(onStreet(b.kit,p.x,p.z,urban?.73:2.1))continue
    if(o.taken?.(p.x,p.z,urban?.9:1.3))continue
    const kind=urban&&streetTree(p.x,p.z)||(school?campusKind:plain)
    const height=urban?kind.height[0]+seed()*kind.height[1]:4.7+seed()*4.1
    const width=urban?kind.width[0]+seed()*kind.width[1]:height
    const y=streetTreeBase(land,clearance,p,width)
    if(y===undefined)continue
    if(urban){
      // The pit is in the paving, which carries its own fill down to the soil.
      if(y>p.y-.01)continue
      avenue(b,p,o,d,width,height,kind)
    }else{
      tree(b,p.x,y,p.z,height,seed)
      if(seed()>.53){
        const other=at(d+1.76,edge+sign*(side+.64),0)
        if(onStreet(b.kit,other.x,other.z,1.43)||o.taken?.(other.x,other.z,1.3))continue
        const base=streetTreeBase(land,clearance,other,3.6)
        if(base!==undefined)tree(b,other.x,base,other.z,1.32+seed()*.74,seed,3.6,true)
      }
    }
  }
}
