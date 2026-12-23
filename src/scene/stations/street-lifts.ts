import * as T from 'three'
import {canvasMap} from '../materials.ts'
import type {Batch} from '../geometry.ts'

// Glass lift towers on the pavement above stations of lines 3, 4 and 9 and of
// the Gimpo Goldline. Shape and
// colours are read from the photographs in docs/seoul-subway-entrances.md. Only
// Suseo, Hanyang University at Ansan, Government Complex Gwacheon, Yangcheon
// Hyanggyo, Samseong Jungang and Sports Complex have mapped positions. The others stand
// beside an exit where the model leaves room, so their place is an estimate.
type Band='blue'|'white'|'dark'
type Lift=Readonly<{station:string,x:number,z:number,yaw:number,curb:boolean,glass:number,frame:number,
  /** Height of the stone plinth below the glazing. */
  base:number,band?:Band,/** Height of the glass, 4.7 m where it is left out. */tall?:number}>
export const streetLiftRows:readonly Lift[]=[
  {station:'정발산',x:-18095.69,z:-10345.67,yaw:-1.13544,curb:false,glass:0x5fae93,frame:0x8fa39c,base:0},
  {station:'마두',x:-17694.9,z:-9486.38,yaw:0.47647,curb:false,glass:0x2e4a52,frame:0x8d9290,base:1.0,band:'blue'},
  {station:'수서',x:10980,z:8743,yaw:2.33056,curb:false,glass:0x2c5a50,frame:0x2c3634,base:0.35},
  {station:'오남',x:18895.01,z:-15459.12,yaw:2.52134,curb:false,glass:0x8d9896,frame:0x3f4444,base:1.2},
  {station:'총신대입구',x:409.72,z:8628.11,yaw:3.14159,curb:false,glass:0x9aa79c,frame:0x3c403c,base:0.5,band:'white'},
  {station:'경마공원',x:2632.32,z:13480.34,yaw:1.98321,curb:false,glass:0x7cbcab,frame:0x9aa8a2,base:1.0,band:'blue'},
  {station:'과천',x:1742.35,z:14716,yaw:2.03444,curb:false,glass:0x2f7f86,frame:0xa9adae,base:0.95,band:'blue'},
  {station:'정부과천청사',x:1025,z:15607,yaw:0.83127,curb:false,glass:0x3f8f84,frame:0xc3c7c6,base:0.95,band:'blue'},
  {station:'정부과천청사',x:994,z:15514,yaw:2.47429,curb:false,glass:0x3f8f84,frame:0xc3c7c6,base:0.95,band:'blue'},
  {station:'한대앞',x:-10968,z:28420,yaw:0.6813,curb:false,glass:0x557f78,frame:0x4a4f50,base:0},
  {station:'석촌고분',x:10529.36,z:7082.14,yaw:1.57849,curb:false,glass:0x9dbdb2,frame:0x8b9a94,base:0.3,band:'dark',tall:5.4},
  {station:'송파나루',x:11904.72,z:6172.5,yaw:-2.16556,curb:false,glass:0x9dbdb2,frame:0x8b9a94,base:0.3,band:'dark',tall:5.4},
  {station:'석촌',x:11415.7,z:6790.66,yaw:0.588,curb:false,glass:0x9dbdb2,frame:0x8b9a94,base:0.3,band:'dark',tall:5.4},
  {station:'걸포북변',x:-24044.09,z:-7315.66,yaw:-1.44644,curb:false,glass:0x8ea09f,frame:0x2f3437,base:0.45,band:'white',tall:5.2},
  {station:'고촌',x:-18387.93,z:-3994.48,yaw:-2.55359,curb:true,glass:0x8ea09f,frame:0x2f3437,base:0.45,band:'white',tall:5.2},
  {station:'고촌',x:-18367.2,z:-3883.38,yaw:0.60229,curb:false,glass:0x8ea09f,frame:0x2f3437,base:0.45,band:'white',tall:5.2},
  {station:'풍무',x:-21701.35,z:-5176.98,yaw:0.97334,curb:false,glass:0x8ea09f,frame:0x2f3437,base:0.45,band:'white',tall:5.2},
  {station:'양천향교',x:-12066.5,z:-292,yaw:-0.16515,curb:false,glass:0x9fb0ad,frame:0x5f5a55,base:0.3,tall:5.2},
  {station:'삼성중앙',x:6667.7,z:5856.4,yaw:0.41619,curb:true,glass:0x9dbdb2,frame:0x8b9a94,base:0.3,band:'dark',tall:5.4},
  {station:'종합운동장',x:8770.1,z:6089.7,yaw:-1.3423,curb:false,glass:0x9dbdb2,frame:0x8b9a94,base:0.3,band:'dark',tall:5.4}
]
const key=(x:number,z:number)=>Math.floor(x/176)+','+Math.floor(z/176)
const size=3

function bandSign(b:Batch,band:Band){
  const name='Seoul lift '+band
  if(!b.kit.has(name))b.kit.sign(name,canvasMap(512,64,(c,w,h)=>{
    c.fillStyle={blue:'#1f5fc0',white:'#d8d6cc',dark:'#3a3d3f'}[band];c.fillRect(0,0,w,h)
    c.fillStyle=band==='white'?'#2b4f8c':'#f4f6fa';c.textAlign='center';c.textBaseline='middle'
    c.font='700 40px Seoul,"Malgun Gothic",sans-serif';c.fillText('엘리베이터',w*.4,h/2+2)
    c.font='600 22px Seoul,sans-serif';c.fillText('Elevator',w*.72,h/2+4)
    if(band==='dark'){
      // Plain front view of a train on a yellow square.
      c.fillStyle='#f0b51e';c.fillRect(28,4,56,56);c.fillStyle='#26272a';c.fillRect(42,12,28,30);c.fillRect(38,48,36,4)
      c.fillStyle='#f0b51e';c.fillRect(46,18,20,10)
    }
  }))
  b.ownSign(name)
  return name
}

export function streetLifts(b:Batch,land:{ground(x:number,z:number):number},tile:string){
  for(const e of streetLiftRows){
    if(key(e.x,e.z)!==tile)continue
    const s=Math.sin(e.yaw),c=Math.cos(e.yaw),r=size/2
    const ground=(u:number,v:number)=>land.ground(e.x+c*u+s*v,e.z-s*u+c*v)
    const grades=[[0,0],[-r,-r],[r,-r],[-r,r],[r,r]].map(([u,v])=>ground(u,v)),high=Math.max(...grades),low=Math.min(...grades)
    if(!Number.isFinite(high+low))continue
    const y=high+(e.curb?.52:.12),height=e.tall??4.7
    const box=(mat:string,u:number,h:number,v:number,w:number,t:number,l:number,color:number)=>
      b.block(mat,e.x+c*u+s*v,y+h,e.z-s*u+c*v,w,t,l,color,e.yaw)
    const at=(u:number,h:number,v:number)=>new T.Vector3(e.x+c*u+s*v,y+h,e.z-s*u+c*v)
    const skirt=y-low+.2,{glass,frame}=e
    box('granite',0,-skirt/2+.02,-.7,size,skirt,size+1.4,0xb0aea7)
    // Three glazed sides on a stone plinth. The door side stays clear below.
    if(e.base>0){
      box('granite',0,e.base/2,r-.06,size,e.base,.14,0xbdbab2)
      for(const o of [-1,1])box('granite',o*(r-.06),e.base/2,0,.14,e.base,size,0xbdbab2)
    }
    const mid=(e.base+height)/2,tall=height-e.base
    box('glass',0,mid,r-.05,size-.1,tall,.04,glass)
    for(const o of [-1,1])box('glass',o*(r-.05),mid,0,.04,tall,size-.1,glass)
    box('glass',0,(2.55+height)/2,-r+.05,size-.1,height-2.55,.04,glass)
    for(const o of [-1,1])box('glass',o*1.08,1.28,-r+.05,.7,2.5,.04,glass)
    box('glass',0,height+.02,0,size,.05,size,glass)
    // Steel posts, two rails and the head frame.
    for(const u of [-1,1])for(const v of [-1,1])box('steel',u*(r-.05),height/2,v*(r-.05),.12,height,.12,frame)
    for(const h of height>5?[1.3,2.6,3.65,4.5,height]:[2.6,3.65,height]){
      for(const o of [-1,1]){
        box('steel',o*(r-.05),h,0,.08,.09,size-.2,frame);box('steel',0,h,o*(r-.05),size-.2,.09,.08,frame)
      }
    }
    // The shaft with its steel doors inside the glass.
    box('steel',0,1.5,.35,1.9,3,1.7,0x6d7475)
    for(const o of [-1,1])box('steel',o*.27,1.08,-.52,.52,2.1,.03,0xb7bcbd)
    // Glass awning on two stays over the door.
    b.quad('glass',at(-1.35,2.62,-r),at(1.35,2.62,-r),at(1.35,2.78,-r-1.15),at(-1.35,2.78,-r-1.15),glass)
    for(const o of [-1,1])b.rod('steel',at(o*1.2,3.6,-r),at(o*1.2,2.8,-r-1.05),.022,frame)
    if(e.band){
      const sign=bandSign(b,e.band),h=e.band==='dark'?3.15:e.tall&&e.band==='white'?1.25:Math.max(e.base+.75,2.1)
      for(const o of [-1,1])b.block(sign,e.x+c*o*(r+.01),y+h,e.z-s*o*(r+.01),.03,.32,size-.1,0xffffff,e.yaw)
      b.block(sign,e.x+s*(r+.01),y+h,e.z+c*(r+.01),size-.1,.32,.03,0xffffff,e.yaw)
    }
    // Handrails beside the level approach.
    for(const o of [-1,1]){
      const foot=(v:number)=>ground(o*1.3,v)-y
      const a=-r-.15,z=-r-2.1
      for(const h of [.55,.9])b.rod('steel',at(o*1.3,foot(a)+h+.1,a),at(o*1.3,foot(z)+h+.05,z),.022,0xb9bdbe)
      for(const v of [a,z])b.rod('steel',at(o*1.3,foot(v)-.05,v),at(o*1.3,foot(v)+1,v),.026,0xb9bdbe)
    }
  }
}
