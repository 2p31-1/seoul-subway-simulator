import {gapAt,gimpoLead} from './way.ts'
import {smoothstep} from '../lines.ts'
import * as T from 'three'
import type {Course,Platform} from '../course.ts'
import {Batch,HALF,PI,random} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import {pine} from './pine.ts'
import {stationSurvey} from './station-survey.ts'
import type {signs} from './signs.ts'
import {ballast} from './ballast.ts'
import {railCentre} from './turnout.ts'
import {grassClump} from './verge.ts'

type Labels=ReturnType<typeof signs>
type Point=[t:number,q:number]
const zinc=0xb9bcb6,ivory=0xdfddd1,blueGlass=0x416a73,lineGold=0xb29456
const boxShape=new T.BoxGeometry()
const cylinder=new T.CylinderGeometry(1,1,1,36)

// Local survey axes in metres. t increases towards Gimpo Airport and
// q towards the maintenance sheds. Keep the depot fixed as the train
// turns south. Both directions have a different OSM stop position.
const yaw=1.91694508
const dx=-Math.sin(yaw),dz=-Math.cos(yaw)
const level=(t:number)=>14.5-Math.max(0,t-65)*.0046
function point(t:number,q:number,y:number){
  return new T.Vector3(-16016+dx*t-dz*q,level(t)+y,-1380.1+dz*t+dx*q)
}
const up=new T.Vector3(0,1,0)
// The same box geometry carries 3 m and 300 m slabs. Use world metres
// for the surface grain and normal rather than one UV repeat per box.
function yardMaterials(b:Batch){
  if(b.kit.has('depot ballast'))return
  const map=b.kit.keep(new T.TextureLoader().load('./materials/sparse_grass_diff_1k.jpg'))
  map.wrapS=map.wrapT=T.RepeatWrapping;map.anisotropy=8
  const turf=new T.MeshStandardMaterial({roughness:1,map})
  const crushed=b.kit.material(ballast(b.kit)).clone() as T.MeshStandardMaterial
  const tile=(key:string,m:T.MeshStandardMaterial,scale:number)=>{
    m.customProgramCacheKey=()=>key
    m.onBeforeCompile=shader=>{
      shader.vertexShader=shader.vertexShader.replace('#include <uv_vertex>',`
        #include <uv_vertex>
        vec3 world=(instanceMatrix * vec4(position,1.)).xyz;
        vMapUv=(world.xz+world.y*vec2(.92,.61))*${scale};
        #ifdef USE_NORMALMAP
          vNormalMapUv=vMapUv;
        #endif
      `)
    }
    b.kit.set(key,m)
  }
  tile('depot grass',turf,.16)
  // Clear corrugated sheet. The sky and the sun come through it.
  b.kit.set('gaehwa canopy',new T.MeshStandardMaterial({roughness:.37,transparent:true,opacity:.24,depthWrite:false}))
  tile('depot ballast',crushed,.58)
}
function strip(b:Batch,key:string,a:T.Vector3,z:T.Vector3,width:number,height:number,color:number,roll=0){
  const axis=z.clone().sub(a),length=axis.length()
  const side=new T.Vector3().crossVectors(up,axis).normalize()
  const normal=new T.Vector3().crossVectors(axis,side).normalize()
  const matrix=new T.Matrix4().makeBasis(side,normal,axis.normalize())
  if(roll)matrix.multiply(new T.Matrix4().makeRotationZ(roll))
  matrix.scale(new T.Vector3(width,height,length+.017)).setPosition(a.clone().lerp(z,.5))
  b.add(boxShape,key,matrix,color)
}

function shelter(b:Batch,st:Platform,c:number,f:number,labels:Labels,bench:(d:number,x:number,s:number)=>void){
  const dir=b.course.dir,at=(t:number)=>st.d+t*dir
  const a=Math.min(at(-37),at(65)),z=Math.max(at(-37),at(65))
  // Steel space truss under a transparent barrel vault.
  // Platform reference: m8zceTXHcBU at 02:00 and F3eXA1j1wWw at 02:05.
  const survey=stationSurvey(b.course.line.code,st.stop.code)
  const steel=survey.beam??0x9b9e9a
  const rise=(x:number)=>6.34-1.02*(x/4.84)**2
  // The lower tube leaves the eaves with the arch and bows once on each
  // side of the column, so each frame reads as two flat crescents.
  const chord=(x:number)=>{
    const u=Math.min(1,Math.abs(x)/4.84)
    return 5.2+.12*(1-u)+.2*Math.sin(Math.PI*u)
  }
  for(let j=-6;j<6;j++){
    const x=j*.806,h=rise(x),xx=x+.806,y=rise(xx)
    b.sweep('gaehwa canopy',a,z,[[c+x,h],[c+xx,y]],survey.ceiling??0xe6e4de)
    b.sweep('paint',a,z,[[c+x,h-.01],[c+x,h-.085],[c+x+.045,h-.085],[c+x+.045,h-.01]],steel)
    // Slim ribs cross the purlins and divide the sheet into square panes.
    for(let i=0;i<68;i++)b.rod('paint',b.coord(a+.75+i*1.5,c+x,h-.03),b.coord(a+.75+i*1.5,c+xx,y-.03),.038,steel)
  }
  for(let i=0;i<=17;i++){
    const t=-37+i*6,d=at(t)
    for(let j=-6;j<6;j++){
      const x=j*.806,xx=x+.806,h=rise(x)-.12,y=rise(xx)-.12
      const low=chord(x),next=chord(xx)
      b.rod('paint',b.coord(d,c+x,h),b.coord(d,c+xx,y),.12,steel)
      b.rod('paint',b.coord(d,c+x,low),b.coord(d,c+xx,next),.12,steel)
      b.rod('paint',b.coord(d,c+x,j%2?low:h),b.coord(d,c+xx,j%2?y:next),.075,steel)
    }
    if(i%2===0){
      // Round-cornered base in three courses of large cream tiles, with
      // one dark column and a bent service pipe on either side of it.
      const tile=0xd6cab0,joint=0x9d9482,half=.7,deep=.77,corner=.16
      for(const [grow,h,tall,color] of [[0,.85,1.7,tile],[.004,.06,.12,0x5b554d],[.003,.59,.012,joint],[.003,1.15,.012,joint]]){
        b.box('base',d,c,f+h,2*(half+grow-corner),tall,2*(deep+grow),color)
        b.box('base',d,c,f+h,2*(half+grow),tall,2*(deep+grow-corner),color)
      }
      for(const u of [-1,1])for(const s of [-1,1])b.pole('base',d+u*(deep-corner),c+s*(half-corner),f+.85,corner,1.7,tile)
      b.box('paint',d,c,f+1.7+(5.72-f-1.7)/2,.41,5.72-f-1.7,.41,survey.postColor??zinc)
      for(const s of [-1,1]){
        const x=c+s*.45,top=4.94
        b.rod('steel',b.coord(d,x,f+1.7),b.coord(d,x,top-.16),.095,0xb4b2ac)
        b.rod('steel',b.coord(d,x,top-.16),b.coord(d,x+s*.16,top),.095,0xb4b2ac)
        b.rod('steel',b.coord(d,x+s*.16,top),b.coord(d,c+s*4.6,top+.17),.095,0xb4b2ac)
        b.rod('paint',b.coord(d,c+s*.2,4.55),b.coord(d,c+s*3.06,5.36),.116,steel)
        b.face(labels.pole,d,c+s*(half+.004),f+1.27,.42,.56,s*HALF)
        if(i<16)b.pipe('paint',d,at(t+12),c+s*.34,5.68,.08,steel)
      }
      if(i%4===0){
        // Wheeled fire extinguisher leaning on the base.
        b.pole('red',d+.95,c,f+.42,.115,.66,0x9c2020)
        b.pole('steel',d+.95,c,f+.79,.043,.1,0x474949)
        b.box('paint',d+.9,c,f+.94,.26,.03,.03,0x9c2020)
        b.box('rubber',d+.93,c,f+.09,.34,.17,.17,0x232425)
      }
    }else if(i<17){
      const panel=i%4===1
      const x=c-1.8
      for(const s of [-1,1]){
        b.box('steel',d,x+s*.83,4.783,.043,1.61,.044,steel)
        b.face(panel?labels.led:labels.platform,d+s*.102,x,3.87,2.38,panel?.67:.48,s===1?PI:0)
      }
      b.box('rubber',d,x,3.87,2.5,panel?.754:.578,.19,0x24272a)
      if(panel)bench(d,c,1)
      else{
        b.box('steel',d,c,f+1.58,.132,.84,3.68,0x596360)
        for(const s of [-1,1]){
          b.face(labels.nameFor(s>0),d,c+s*.071,f+1.58,3.56,.743,s*HALF)
          b.box('steel',d+s*1.6,c,f+.64,.068,1.3,.066,steel)
        }
      }
    }
  }
  for(const s of [-1,1]){
    const x=c+s*4.838
    b.sweep('paint',a,z,[[x,5.42],[x,4.79],[x-s*.115,4.79]],0xa09e92)
    b.sweep('paint',a,z,[[x+s*.012,4.89],[x+s*.012,5.08]],lineGold)
    for(const h of [4.84,5.32])b.sweep('steel',a,z,[[x+s*.019,h],[x+s*.019,h+.049]],0x686e6c)
    for(let i=0;i<34;i++)b.box('lamp',at(-35.5+3*i),c+s*2.01,5.34,.146,.046,2.83,0xe1e9e7)
  }
}

// The ticket hall is at the buffer end of the island. The passenger
// bridge runs to the bus terminal, on the opposite side from the depot.
// OSM ways 226245410, 226245428, 1055850971 and 1055850972.
function concourse(b:Batch,st:Platform,c:number,f:number,labels:Labels){
  const dir=b.course.dir,at=(t:number)=>st.d+dir*t,x=(q:number)=>c-dir*q
  const facade=at(-33)
  b.box('base',at(-81),c,7.38,31.3,1.52,96,0xb1b6b4)
  b.box('steel',at(-81),c,11.03,31.28,5.93,95.9,blueGlass)
  b.box('base',at(-81),c,14.26,32.4,.64,96.98,0xc7c9c6)
  // Open sightline under the hall, visible on 1dCc7_OklwE at 04:51.
  // The upper floors span the tracks. Only the sides reach ground level.
  b.box('cement',at(-71),c,-.711,31.2,.55,76,0x948d82)
  b.box('cement',at(-133),c,-.383,31.2,1.04,51,0xada99a)
  for(let i=0;i<=14;i++){
    b.box('steel',at(-139),c-14+2*i,.905,.093,1.62,.091,0x515d57)
    if(i===14)continue
    for(const y of [.51,1.19,1.69])
      b.box('steel',at(-139),c-13+2*i,y,2.01,.051,.055,0x5f7066)
  }
  const seed=random(307)
  if(b.kit.has('Seoul foliage'))for(let i=-2;i<=2;i++){
    const p=b.coord(at(-145+seed()*4),c+i*4.51,.13)
    tree(b,p.x,p.y,p.z,3.91+seed()*3.66,seed,3.71)
  }
  for(const k of [-1,1]){
    b.box('cement',at(-111),x(k*12.82),2.61,5.56,8.24,36,0xb9b9b0)
    for(let j=0;j<6;j++){
      const d=at(-38-j*15.7)
      b.box('cement',d,x(k*9.7),3.07,.643,7.16,.91,0xb3b5b1)
      b.box('steel',d,x(k*6.06),6.11,7.53,.32,.4,0x7b7e7a)
      for(let i=0;i<3;i++)b.box('steel',d,x(k*(9.23-i*.13)),5.27,.08,.089,15.75,0x777773)
    }
    b.box('base',at(-79),x(k*11.97),-.337,4.68,.73,91,0x868580)
    const wall=x(k*14.81)
    b.box('cement',at(-63),wall,2.99,1.66,7.66,60,0xc5c8c4)
    b.box('steel',at(-63),wall+k*dir*.846,3.14,.089,2.86,58,blueGlass)
    for(let i=0;i<=30;i++)b.box('base',at(-33-2*i),wall+k*dir*.94,3.13,.117,3.16,.086,zinc)
    for(let i=0;i<=12;i++){
      const d=at(-33-8*i)
      b.box('base',d,x(k*15.74),10.99,.254,6.31,.204,ivory)
      for(const j of [-1,1])b.rod('base',b.coord(d,x(k*15.94),8.02),b.coord(d+dir*4*j,x(k*15.94),14.17),.086,ivory)
    }
    for(const y of [8.19,11.08,13.87])b.box('steel',at(-81),x(k*15.7),y,.185,.154,96,zinc)
    b.box('cement',at(-72.8),x(k*2.39),3.51,.42,6.43,21.4,0xc4c4be)
    b.box('steel',at(-72.8),x(k*2.61),3.03,.087,1.91,20.5,blueGlass)
    // Divide the track-facing ribbon into bays within the glazing depth.
    for(let i=-2;i<=2;i++)b.box('base',at(-72.8+i*4.1),x(k*2.64),3.03,.046,1.93,.105,zinc)
    for(const y of [2.08,3.61,3.98])b.box('base',at(-72.8),x(k*2.64),y,.046,.075,20.5,zinc)
    for(let i=0;i<4;i++)b.box('lamp',at(-40-13*i),x(k*3.43),6.49,.18,.06,4.2,0xe8f0ff)
  }
  for(let i=-8;i<=8;i++)b.box('steel',facade,c+i*1.9,10.98,.093,5.94,.19,zinc)
  for(const y of [8.08,10.11,12.16,13.92])b.box('base',facade,c,y,31.49,.136,.24,zinc)
  // Projecting sunshades flank the nameboard, aligned to the glazing grid.
  for(const k of [-1,1]){
    for(const q of [5.7,15.2])b.box('base',at(-32.84),x(k*q),11,.31,5.94,.49,ivory)
    for(const y of [10.11,12.16])b.box('steel',at(-32.65),x(k*10.45),y,9.5,.16,.84,ivory)
  }
  b.box('paint',at(-32.96),c,7.66,31.32,.24,.14,lineGold)
  b.box('base',facade,c,10.83,10.37,2.12,.74,0x272e34)
  b.face(labels.exterior,facade+dir*.39,c,10.83,10.14,2.01,dir>0?PI:0)
  b.box('rubber',at(-39),c,f+2.79,3.16,.861,.169,0x24282a)
  b.face(labels.exit,at(-38.91),c,f+2.79,3.01,.759,dir>0?PI:0)
  for(const k of [-1,1])b.pole('steel',at(-39),c+k*1.04,5.36,.038,2.72,zinc)
  // The platform runs on under the hall, below white slatted panels and
  // two rows of lamps, past square columns clad in pale panels.
  b.box('light',at(-47.4),c,6.55,9.2,.05,28.6,0xc9c8c3)
  for(let i=-15;i<=15;i++)b.box('base',at(-47.4),c+i*.3,6.522,.014,.012,28.6,0x86857f)
  for(let i=0;i<9;i++)for(const k of [-1,1])b.box('lamp',at(-35-3.1*i),c+k*1.9,6.505,.13,.03,1.5,0xf2f5f6)
  for(const t of [-41.5,-50.5,-59.5]){
    b.box('base',at(t),c,(f+6.52)/2,1.02,6.52-f,1.02,0xcfccc4)
    b.box('base',at(t),c,f+.06,1.05,.12,1.05,0x4f4b46)
    for(let h=.62;h<6.4-f;h+=.62)b.box('base',at(t),c,f+h,1.028,.012,1.028,0x7f7c75)
  }
  const d=at(-86.4)
  b.box('steel',d,x(-41.67),9.17,53.32,4.11,6.88,0x498387)
  for(const h of [6.99,11.31])b.box('base',d,x(-41.67),h,53.53,.303,7.12,0xb8b8b5)
  for(let i=0;i<27;i++)b.box('base',d,x(-15.62-2*i),9.13,.058,4.11,6.95,zinc)
  for(const q of [-22,-45,-65])b.pole('cement',d,x(q),-.4,.66,14.68,0xb1b7b6)
  const hub=x(-88.47)
  b.box('base',at(-98),hub,1.3,39.43,16.29,113,0xb9bebb)
  for(let j=0;j<4;j++){
    b.box('steel',at(-98),hub,-3.95+j*3.89,39.7,2.44,113.14,0x45656b)
    b.box('base',at(-98),hub,-5.39+j*3.89,40.17,.5,113.6,0xd3d4d1)
  }
  for(let j=0;j<15;j++)b.box('base',at(-42-j*8),hub,1.21,39.98,16.36,.46,ivory)
  // Track batches supply both terminal buffers at the surveyed end.
}

// The glass lobby of exit 1 stands at the road-side corner of the hall and
// carries the station name in free letters. Its place, size and colours are
// read from Commons photos of 2018 and earlier, not from a survey.
const letters:[q:number,y:number,w:number,h:number][][]=[
  // 개
  [[-.52,.52,.62,.17],[-.3,.02,.17,.98],[.18,0,.17,1.7],[.62,0,.17,1.9],[.4,.05,.3,.17]],
  // 화
  [[-.25,.86,.34,.16],[-.25,.62,.9,.16],[-.25,-.42,.17,.34],[-.25,-.62,1.1,.17],[.55,0,.17,1.9],[.78,.02,.32,.17]],
  // 역
  [[.36,.68,.36,.16],[.36,.3,.36,.16],[.62,.32,.17,1.12],[.02,-.46,1.36,.17],[.62,-.7,.17,.56]],
]
const rounds:[letter:number,q:number,y:number,r:number][]=[[1,-.25,.17,.3],[2,-.24,.48,.39]]
function lobby(b:Batch,st:Platform,c:number){
  const dir=b.course.dir,at=(t:number)=>st.d+dir*t,x=(q:number)=>c-dir*q
  const near=-16.4,wide=12.6,mid=near-wide/2,front=-29,deep=27,foot=-.95,top=15.7,tall=top-foot
  const teal=0xa6c6c9,frame=0xc9cdca,blue=0x1f5fb4
  b.box('paint',at(front-deep/2),x(mid),(top+foot)/2,wide,tall,deep,teal)
  b.box('base',at(front-deep/2),x(mid),top+.12,wide+.5,.34,deep+.5,frame)
  for(let i=0;i<=6;i++)b.box('base',at(front+.05),x(near-wide*i/6),(top+foot)/2,i%6?.09:.42,tall,.16,frame)
  for(let i=0;i<=9;i++)b.box('base',at(front-deep*i/9),x(near-wide-.03),(top+foot)/2,.14,tall,.12,frame)
  for(let y=5.4;y<top;y+=1.14){
    b.box('base',at(front+.05),x(mid),y,wide,.075,.14,frame)
    b.box('base',at(front-deep/2),x(near-wide-.03),y,.12,.075,deep,frame)
  }
  // Blue canopy on two round columns, with the dark doorway beneath.
  b.box('paint',at(front+2.6),x(mid),3.95,wide+5.4,1.1,6.4,blue)
  b.box('light',at(front+2.6),x(mid),3.38,wide+4.8,.05,6,0xb9bbb7)
  for(const k of [-1,1])b.pole('base',at(front+4.6),x(mid+k*(wide/2+.6)),1.2,.46,4.4,frame)
  b.box('steel',at(front+.1),x(mid),1.2,wide-.9,4.1,.12,0x37484c)
  b.box('paint',at(front+5.84),x(mid),3.95,3.4,.5,.06,0x2b2d30)
  // The road-side eaves of the hall carry the same blue.
  b.box('paint',at(-81),x(-16.3),14.3,.34,.72,97.2,blue)
  // The letters face the arriving train, so they read against q.
  const scale=1.16
  letters.forEach((strokes,i)=>{
    const centre=mid-(i-1)*3.7
    for(const [q,y,w,h] of strokes)b.box('base',at(front+.42),x(centre-q*scale),15.2+y*scale,w*scale,h*scale,.2,ivory)
    for(const [n,q,y,r] of rounds)if(n===i)for(let j=0;j<10;j++){
      const e=2*PI*(j+.5)/10
      b.box('base',at(front+.42),x(centre-(q+r*Math.cos(e))*scale),15.2+(y+r*Math.sin(e))*scale,.17*scale,2.1*r*Math.tan(PI/10)*scale,.2,ivory,0,0,dir*e)
    }
  })
}

function block(b:Batch,material:string,t:number,q:number,h:number,w:number,y:number,l:number,color:number,slope=0){
  const p=point(t,q,h)
  b.block(material,p.x,p.y,p.z,w,y,l,color,yaw-Math.atan(slope))
}

// OSM 226245433 is the loop around the sheds. The single access track
// (420058750) runs beside it, joined by 420058747, then continues past
// the storage ladder as a headshunt. The first 41 m follow the running
// road in way.ts. The far side of the depot remains simplified.
const shedTracks=[62,70.7,76.7,82.7,90.5,96.9,102.8,112,116.1,121,126.4]
const headshunt:Point[]=[
  [374.1,3.1],[399.2,8.6],[416.5,15.2],[429.7,19.9],[447.7,28.4],[483.2,46.9],[520.2,62.3],[548.1,73.8],[593.6,92.6],[619,100.9],[644,105.3],[665.8,106.8],[803.2,108.1],[834.3,111.3],[932.5,125.4],[979.1,126.2],[1012.9,125.6],[1050.1,124.2],[1077.6,121.1],[1113.4,114.2]
]
// OSM 1162782623–30. Each of the eight buffer roads joins a node
// on the loop, so a reversing move can reach it from the headshunt.
const sidings:Point[][]=[
  [[254.9,30.9],[350.5,44.9],[396,51],[431,60.1],[467,70.1],[494,77.8],[538,89.3],[601.6,105.6]],
  [[250,44.4],[346,58.3],[446,71.4],[494,77.8]],
  [[251,40.6],[347,54.6],[452,67.8],[467,70.1]],
  [[252,37.2],[348,51.2],[431,60.1]],
  [[335,25.5],[404,35.8],[454,47.7],[501,65]],
  [[335,29.8],[406,39.6],[421,42.8],[474,58.1],[501,65],[536.5,77.7]],
  [[335,33.3],[396.7,43.2],[423,49.3],[467,61],[495,67.9],[529,79.7],[571,93.5]],
  [[334,37.9],[395,47.2],[419,52.9],[529,79.7]],
]
const fan:Point[][]=[
  [[-120,116],[-112,100],[-102,79],[-89,60],[-73,43],[-52,27],[-29,15],[-5,7.5],[23,5.8],[65,6.09],[355,8.1],[378,9.6],[401,14.7],[424,24.2],[446,32.2],[518.2,68.2],[536.5,77.7],[571,93.5],[601.6,105.6],[680.2,121.9]],
  headshunt,[[446,32.2],[483.2,46.9]],...sidings,
  [[140,62],[160,62.3],[188,64.4],[218,70.5],[246,79.5],[289,96.3],[313,104.9],[345,113.6]],
  [[140,70.7],[161,71],[188,73.7],[215,80.1],[288,100.7],[313,104.9]],
  [[140,76.7],[161,77],[187,79.7],[213,85.1],[286,105.6],[345,113.6],[436,125.6],[544.1,125.8],[585.7,126.3],[676.2,127.4],[743.7,127],[833.6,128.7],[858.8,129.2],[897.1,130],[950.3,131]],
  [[140,82.7],[162,83],[187,85.5],[211,90.9],[260,103.4]],
  [[140,90.5],[162,90.8],[184,92.4],[260,103.4],[284,110.6],[307,116.2]],
  [[140,96.9],[162,97.3],[183,98.1],[307,116.2],[381,124.2],[436,125.6]],
  [[140,102.8],[162,103.1],[185,105.8],[306,122.1],[323,123.6],[358,124],[381,124.2]],
  [[140,112],[170,112.4],[216,118.5],[258,124.1],[295,128.9]],
  [[140,116.1],[190,116.9],[216,118.5]],
  [[140,121],[230,122.5],[258,124.1]],
  [[140,126.4],[175,127],[295,128.9],[310,129.2],[335,126.7],[358,124]],
  // Inspection roads, scissors and return to the headshunt (420058745,
  // 420058770/781/810 and 420058744/748).
  [[544.1,125.8],[600.9,121.4],[630.7,120.4],[680.2,121.9],[711.8,122.3],[743.7,127]],
  [[711.8,122.3],[833.8,124.7],[860.7,124.6],[902.7,123.8],[932.5,125.4]],
  [[858.8,129.2],[876.9,127],[902.7,123.8]],
  [[860.7,124.6],[876.9,127],[897.1,130]],
  // Entrances to the three-track service building (420058713).
  [[520.2,62.3],[559,72.9],[599.5,78.3],[620.4,78.5],[641.5,79.5]],
  [[559,72.9],[594.5,81.9],[620.8,84.5],[641.1,84.9]],
  [[548.1,73.8],[593.1,85.7],[621.1,89.3],[640.9,89.7]]
]

function tracks(b:Batch,rows:Point[][],entry:number){
  const grey=0x888e8b
  const anchors=new Map<number,{q:number,shift:number}[]>()
  // The two game directions have different grades. The lead meets the
  // yard at 374.1 and regains the yard grade before OSM 420058747 joins it.
  const dip=(t:number)=>entry*(1-smoothstep(headshunt[0][0],headshunt[5][0],t))
  for(const row of rows){
    const near=row[0][1]<50||row[0][0]<0
    for(let i=1;i<row.length;i++){
      const [t,x]=row[i-1],[u,z]=row[i]
      const d=Math.hypot(u-t,z-x)
      const rise=(a:number)=>row===headshunt?dip(t)*(1-a)+dip(u)*a:0
      const side=(a:number,q:number,y:number)=>point(t+a*(u-t)-q*(z-x)/d,x+a*(z-x)+q*(u-t)/d,y+rise(a))
      const slab=(key:string,q:number,h:number,w:number,height:number,color:number)=>
        strip(b,key,side(0,q,h),side(1,q,h),w,height,color)
      slab('depot ballast',0,-.479,3.12,.49,0xb2a692)
      if(row===headshunt&&t<headshunt[5][0])slab('base',0,-1.97,3.63,2.61,0x837861)
      for(const k of [-1,1]){
        strip(b,'depot ballast',side(0,k*1.756,-.49),side(1,k*1.756,-.49),.664,.13,0xa99c88,k*.68)
        slab('steel',k*.751,-.089,.082,.156,0x744f36)
        slab('chrome',k*.751,-.014,.069,.029,0xccccbf)
      }
      const count=Math.ceil(d/(near?.69:1.24))
      for(let j=0;j<count;j++){
        const p=(j+.5)/count
        strip(b,'sleeper',side(p,-1.15,-.222),side(p,1.15,-.222),.23,.137,0x928d83)
      }
      // Messenger and contact wire with suspension droppers.
      for(const h of [4.6,5.58])slab('steel',0,h,.032,.034,0x4e4a45)
      const drops=Math.ceil(d/6)
      for(let j=0;j<drops;j++){
        const p=(j+.5)/drops
        b.rod('base',side(p,0,4.6),side(p,0,5.58),.015,grey)
      }
      for(let t0=Math.ceil((t-14)/35)*35+14;t0<u;t0+=35){
        const q=x+(z-x)*(t0-t)/(u-t)
        const axes=anchors.get(t0)??[]
        if(!axes.some(a=>Math.abs(a.q-q)<1.3))axes.push({q,shift:rise((t0-t)/(u-t))})
        anchors.set(t0,axes)
      }
    }
    if(sidings.includes(row)||row===headshunt){
      // Stop faces point along the rails towards the train. The headshunt
      // is the only modelled dead end facing back towards the station.
      const sign=row===headshunt?-1:1
      const [t,x]=sign>0?row[0]:row.at(-1)!
      const [u,z]=sign>0?row[1]:row.at(-2)!
      const slope=(z-x)/(u-t)
      block(b,'steel',t,x,.48,1.86,1.08,.43,0x414749,slope)
      block(b,'paint',t+.24*sign,x+.24*sign*slope,.93,2.08,.27,.09,0xe5b34e,slope)
      for(const k of [-1,1])block(b,'rubber',t+.34*sign-.61*k*slope,x+.34*sign*slope+.61*k,.93,.35,.33,.16,0x252628,slope)
    }
  }
  for(const [t,list] of anchors){
    list.sort((a,b)=>a.q-b.q)
    let left=0
    for(let i=0;i<list.length;i++){
      // A mast in a narrow gap would foul the next road. Wait for
      // sufficient space even if that makes the portal a little wider.
      if(i+1<list.length){
        const gap=list[i+1].q-list[i].q
        if(gap<5.8||gap<13&&list[i].q-list[left].q<28)continue
      }
      const start=list[left].q,end=list[i].q
      const lo=start-2.4,hi=end+2.46,mid=(lo+hi)/2
      const bracket=(q:number)=>{
        const pier=entry<0&&q<=cutEdge(t)?-entry+.32:.13
        block(b,'cement',t,q,.014-pier/2,.58,1.22+pier,.64,0x878788)
        block(b,'base',t,q,3.74,.207,6.43,.237,grey)
        for(const k of [-1,1])block(b,'steel',t,q+k*.105,3.74,.061,6.43,.326,0x878e8a)
      }
      bracket(hi)
      if(i>left){
        bracket(lo)
        for(const h of [6.37,6.91])block(b,'base',t,mid,h,hi-lo,.085,.166,grey)
        const n=Math.ceil((hi-lo)/.83)
        for(let j=0;j<n;j++){
          const q=lo+(hi-lo)*j/n
          b.rod('base',point(t,q,j%2?6.37:6.91),point(t,q+(hi-lo)/n,j%2?6.91:6.37),.034,grey)
        }
      }else{
        block(b,'base',t,start+.83,6.35,3.29,.112,.119,grey)
        b.rod('steel',point(t,hi,6.89),point(t,start,6.35),.038,grey)
      }
      for(const {q,shift} of list.slice(left,i+1)){
        block(b,'base',t,q,6.01+shift/2,.065,.87-shift,.068,grey)
        block(b,'rubber',t,q,6.14,.139,.34,.132,0x645347)
        block(b,'base',t,q+.48,5.46+shift/2,.059,1.79-shift,.058,grey)
        block(b,'steel',t,q+.23,4.625+shift,.82,.045,.078,grey)
      }
      left=i+1
    }
  }
}

// Short scissors in front of the terminal (OSM 226245407/422).
// This is scenery only. The simulation continues on its assigned route.
function scissorsPlan(c:Course,st:Platform){
  const center=st.d+c.dir*215,half=41
  const a=center-half,z=center+half
  const span=gapAt(c,center)
  const position=(d:number)=>{
    const t=Math.min(1,Math.max(0,(d-a)/(z-a)))
    return t*t*(3-2*t)
  }
  return {center,half,a,z,span,position}
}
/** The two roads of the scissors at d. */
export function scissorsAxes(c:Course,d:number){
  const st=c.line.code==='K9'?c.nearest(d):undefined
  if(st?.stop.code!=='901'||Math.abs(d-st.d-c.dir*215)>41)return []
  const {span,position}=scissorsPlan(c,st)
  return [span*position(d),span*(1-position(d))]
}
function scissors(b:Batch,st:Platform){
  const c=b.course,w=railCentre(c.line.train.gauge)
  const {center,half,a,z,span,position}=scissorsPlan(c,st)
  for(const k of [-1,1]){
    const shift=(d:number)=>span*(k<0?position(d):1-position(d))
    for(const x of [-w,w]){
      b.sweep('steel',a+5,z-5,[[x-.061,-.157],[x-.031,-.09],[x-.031,-.02],[x+.031,-.02],[x+.031,-.09],[x+.061,-.157]],
        0x86563b,1,.56,shift,undefined,true)
      b.sweep('chrome',a+5,z-5,[[x-.034,-.02],[x-.033,-.002],[x+.033,-.002],[x+.034,-.02]],
        0xb5aca0,1,.56,shift,undefined,true)
    }
    b.sweep('steel',a,z,[[-.014,4.595],[-.014,4.619],[.014,4.619],[.014,4.595]],0x564945,1,1.6,shift)
    for(const side of [-1,1]){
      const tip=center+side*(half-5),x=shift(tip)
      const toward=x<span/2?1:-1
      b.box('base',tip,x-toward*1.73,-.11,.631,.24,1.21,0x393d42)
      b.box('steel',tip,x-toward*1.73,.028,.65,.059,1.22,0x8e9190)
      for(const j of [-1,1])b.box('steel',tip+j*.22,x-toward*.72,-.11,2.35,.051,.089,0x56575a)
      const frog=center+side*6.13
      b.box('steel',frog,(x<span/2?0:span)+toward*(w-.154),-.075,.076,.119,4.7,0x63574a)
    }
  }
  // The centre of each bearer must line up with the 625 mm track grid.
  b.sweep(ballast(b.kit),a,z,[[.91,-.292],[span/2,-.275],[span-.91,-.292]],0xb4a99a,1.7,2)
  for(let d=Math.ceil(a/.625)*.625;d<z;d+=.625)
    b.box('sleeper',d,span/2,-.214,span-2.4,.124,.248,0x867e73)
}

// Stationary six-car sets. Place each car between two points on its own
// road; the last cars already stand on the curve out of the siding.
// Reference for the open yard and stop faces: skywalker222.tistory.com/486
function stabled(b:Batch,row:Point[]){
  const along=(distance:number):Point=>{
    for(let i=1;i<row.length;i++){
      const [t,q]=row[i-1],[u,x]=row[i]
      const length=Math.hypot(u-t,x-q)
      if(distance<=length)return [t+(u-t)*distance/length,q+(x-q)*distance/length]
      distance-=length
    }
    return row.at(-1)!
  }
  for(let car=0;car<6;car++){
    const start=3.5+car*19.94
    const [t,q]=along(start),[u,z]=along(start+19.94)
    const length=Math.hypot(u-t,z-q),cos=(u-t)/length,sin=(z-q)/length
    const part=(key:string,d:number,x:number,y:number,w:number,h:number,l:number,color:number)=>
      block(b,key,t+d*cos-x*sin,q+d*sin+x*cos,y,w,h,l,color,sin/cos)
    part('base',10,0,2.33,3.09,2.78,19.58,0xbfc1ba)
    part('steel',10,0,3.84,2.88,.28,19.58,0xc6cac4)
    part('base',10,0,.72,2.59,.48,19.57,0x353638)
    part('paint',10,0,1.78,3.121,.45,19.58,lineGold)
    for(const d of [3.57,16.43]){
      part('rubber',d,0,.412,2.46,.738,2.82,0x343737)
      part('base',d,0,4.086,2.27,.29,3.85,0x969b9a)
    }
    for(const d of [5.23,10,14.77])part('steel',d,0,2.66,3.126,1.21,2.36,0x3e4c53)
    for(const d of [2.91,7.64,12.36,17.09]){
      part('steel',d,0,2.23,3.146,2.24,1.65,0xadb4b6)
      part('paint',d,0,1.78,3.156,.45,1.65,lineGold)
      for(const k of [-1,1])part('steel',d+k*.385,0,2.73,3.157,1.02,.546,0x334248)
    }
    if(car===0||car===5){
      const s=car===0?-1:1,x=s>0?19.84:.16
      part('rubber',x,0,2.34,3.09,2.97,.397,0x20242a)
      part('steel',x+s*.211,0,2.77,2.77,1.55,.071,0x24313c)
      part('paint',x+s*.243,0,1.67,3.09,.45,.08,0xb99a59)
      for(const k of [-1,1])part('paint',x+s*.234,.986*k,1.24,.53,.095,.056,0xa55040)
    }
    if(car>0)part('rubber',.04,0,2.21,2.61,2.84,.83,0x303539)
  }
}

function depot(b:Batch){
  // The maintenance hall fronts the fan. Floor openings on the east
  // elevation follow OSM 1162781129 and the individual inspection tracks.
  block(b,'base',69,86.5,5.73,92.4,12.83,139,0xd9dbd9)
  block(b,'paint',69,86.5,12.31,94,.42,140.76,0x6a89a2)
  for(const x of [40.14,132.86]){
    for(let i=0;i<29;i++){
      const t=2.5+4.79*i
      for(const y of [3.03,8.79]){
        block(b,'steel',t,x,y,.32,1.52,3.2,0x6f8f93)
        block(b,'steel',t,x-.21,y,.091,1.6,.068,zinc)
        block(b,'base',t,x-.178,y-.81,.175,.102,3.36,ivory)
      }
      block(b,'base',t+2.35,x,5.8,.327,12.31,.18,zinc)
    }
    block(b,'paint',69,x,11.6,.58,.84,140,0x4b7690)
  }
  for(const q of shedTracks){
    block(b,'rubber',139.08,q,2.54,4,6.24,.91,0x20272b)
    block(b,'steel',139.64,q,6.13,4.12,1.13,.23,0x6d747b)
    block(b,'steel',139.09,q,9.08,4.35,1.98,.39,blueGlass)
    for(const k of [-1,1]){
      block(b,'base',139.53,q+2.056*k,2.88,.196,6.93,.44,zinc)
      for(let i=0;i<4;i++)block(b,'paint',139.77,q+2.056*k,.16+i*.364,.209,.155,.056,0xd9ad35)
    }
  }
  for(const x of [50,66,82,98,114]){
    block(b,'base',69,x,12.99,4.58,1.22,119,ivory)
    block(b,'steel',69,x,12.96,4.77,.62,117,blueGlass)
  }
  block(b,'base',51,181.7,5.62,88,14.1,181,0x9ca4a5)
  for(const h of [2.24,8.34,11.78])block(b,'steel',51,137.55,h,.89,1.52,178,blueGlass)
  // Administration wing with its rounded blue-green curtain wall.
  block(b,'base',-133,43.6,9.2,57.67,19.9,31.66,0xbec7c6)
  for(let i=0;i<6;i++){
    const h=1.45+i*3.13
    block(b,'steel',-133,45,h,55.66,2.31,32.12,0x316072)
    for(const [r,dy,height,col] of [[16.44,0,3.15,0x3a707c],[16.61,1.43,.3,0xc9ccca]]){
      const p=point(-133,18.1,h+dy)
      b.add(cylinder,'base',new T.Matrix4().makeScale(r,height,r).setPosition(p),col)
    }
    for(let j=0;j<21;j++)block(b,'base',-116.91,35+j*1.81,h,.077,2.42,.12,zinc)
  }
  // Two groups of service buildings at the throat (420058705/713).
  for(const [t,q,width,length] of [[650.8,53.5,19.7,48.8],[667,84.9,21,51]]){
    block(b,'base',t,q,-1.71,width,13.68,length,0x956c50)
    block(b,'base',t,q,5.23,width+1.14,.28,length+1.44,0x5482a1)
    for(let j=-2;j<=2;j++){
      block(b,'steel',t+j*8,q-width/2,2.89,.35,1.97,4.58,blueGlass)
      block(b,'base',t+j*8,q-width/2,1.89,.66,.17,4.99,ivory)
    }
  }
  // OSM 1162782617–19 pass through the station end of the shed.
  for(const q of [79.5,84.9,89.7]){
    block(b,'rubber',641.33,q,2.25,4.08,5.2,.36,0x21282a)
    for(const k of [-1,1]){
      block(b,'base',641.12,q+2.1*k,2.25,.17,5.39,.27,zinc)
      for(let j=0;j<4;j++)block(b,'paint',640.97,q+2.1*k,.24+.36*j,.18,.15,.06,0xd9ad35)
    }
  }
}

// Left bank (q=-19) is fixed. Keep the right edge just beyond the
// diverging road until its ballast clears the yard surface.
const widths=[[-156,5.25],[65,5.25],[95,5.25],[150,5.25],[230,5.25],
  [374,8.4],[388,12.8],[403,19.6],[420,25.5],[435,32],[450,15],[483,15],[560,64]]
const cutEdge=(t:number)=>widths.findLast(([a])=>a<=t)?.[1]??5.25
function landscape(b:Batch,st:Platform){
  const rng=random(901)
  // Replace the vertical drop to the coarse DEM with a continuous sloping
  // yard. The front third shares the rail datum with the departure track.
  const pad=(a:number,z:number,x:number,q:number,y:number,color:number,key='base')=>{
    const mid=(x+q)/2
    strip(b,key,point(a,mid,y-.22),point(z,mid,y-.22),q-x,.44,color)
  }
  // A single yard-height slab buried both descending running roads.
  // Open a cut between the service road and the inspection fan. Widen it
  // along the lead and bring its invert below the rail bed in either view.
  const c=b.course
  const shift=(t:number)=>Math.min(0,b.frame(st.d+c.dir*(t+(c.dir<0?2:0))).y-level(t))
  for(let i=1;i<widths.length;i++){
    const [t,edge]=widths[i-1],u=widths[i][0]
    const bottom=(a:number,y:number)=>point(a,(edge-19)/2,y+shift(a))
    strip(b,'base',bottom(t,-4.941),bottom(u,-4.941),edge+19,8.44,0x7f795f)
    if(t<450){
      // Past the platforms the bank on the farm side is grass up to the
      // shoulder of the track.
      const q=t<95?-19:-5.6,mid=(a:number,l:number,r:number)=>bottom(a,-.68).add(point(a,(l+r)/2,0)).sub(point(a,(edge-19)/2,0))
      strip(b,'depot ballast',mid(t,q,edge),mid(u,q,edge),edge-q,.44,0xbcb2a2)
      if(q>-19)strip(b,'depot grass',mid(t,-19,q),mid(u,-19,q),q+19,.44,0x949c75)
    }
    else strip(b,'depot grass',bottom(t,-.88),bottom(u,-.88),edge+19,.44,0x949c75)
    for(const [l,r] of [[-72,-19],[edge,133]]){
      pad(t,u,l,r,-.664,0x949c75,'depot grass')
      strip(b,'base',point(t,(l+r)/2,-4.941),point(u,(l+r)/2,-4.941),r-l,8.44,0x7f795f)
    }
  }
  for(const [t,u] of [[-156,65],[65,560]]){
    pad(t,Math.min(u,383),13.4,17.48,-.565,0x92918c)
    for(const q of [13.69,17.2])pad(t,Math.min(u,383),q,q+.127,-.548,0xdad4bc)
    pad(t,u,-32,-28.6,-.571,0x7e786d)
    for(const q of [-71.8,132.83])pad(t,u,q,q+.32,-.762,0x77786d,'cement')
  }
  // Keep the inspection fan and headshunt on the same embankment as
  // their rails while the terrain falls away on the main-line side.
  for(const [t,u,edge] of [[560,710,64],[710,935,95],[935,1119,105]]){
    pad(t,u,edge,133,-.664,0x949c75,'depot grass')
    const q=(edge+133)/2
    strip(b,'base',point(t,q,-4.941),point(u,q,-4.941),133-edge,8.44,0x777556)
  }
  strip(b,'depot grass',point(560,-4,-.882+shift(560)),point(740,-4,-6.19),136,.44,0x949c75)
  strip(b,'base',point(560,-4,-4.941+shift(560)),point(740,-4,-10.25),136,8.44,0x777556)
  for(const q of [-25.6,11.97]){
    for(let i=-29;i<128;i++){
      const t=i*3.25
      if(q>0&&(t<4||t>368))continue
      block(b,'steel',t,q,.29,.086,1.99,.078,0x477665)
      for(const h of [-.34,.51,1.24])block(b,'steel',t+1.625,q,h,.046,.044,3.26,0x538273)
    }
  }
  // White polytunnels of the farm behind the pines (NRUz2h4sTOs 00:24).
  // Their number, place and size are estimates.
  for(const [t,l] of [[196,42],[246,38],[292,34]])for(const q of [-46,-54.5]){
    const n=8,half=3.2,rise=2.7,at=(i:number,d:number)=>point(d,q+half*Math.cos(PI*i/n),-.66+rise*Math.sin(PI*i/n)**.8)
    for(let i=0;i<n;i++){
      b.quad('paint',at(i,t),at(i,t+l),at(i+1,t+l),at(i+1,t),i===0||i===n-1?0x9fa8a2:0xdde3e2)
      for(const [d,p,r] of [[t,i,i+1],[t+l,i+1,i]]){
        const foot=point(d,q,-.66)
        b.quad('paint',at(p,d),at(r,d),foot,foot,0xc6cecb)
      }
    }
  }
  // Alternating tree rows and paved service roads, visible in F3eXA1j1wWw.
  if(b.kit.has('Seoul foliage')){
    // Pines along the farm road, on the side away from the depot (NRUz2h4sTOs
    // 00:00 to 00:54): tall and close by the station, then lower and wider
    // apart right beside the track, with the fields open behind them.
    for(const [q,a,z,gap,tall] of [[-35,-18,130,2.9,5.4],[-23.6,20,118,2.9,5.4],[-10.6,112,540,4.2,3.9]]){
      for(let t=a;t<z;t+=gap+rng()*2.3){
        const p=point(t,q+rng()*1.3,-.66)
        pine(b,p.x,p.y,p.z,tall+rng()*tall*.75,rng)
      }
    }
    // Clipped shrubs in front of the maintenance hall.
    for(let t=8;t<138;t+=3.4+rng()*2.6){
      const p=point(t,34.6+rng()*1.6,-.5)
      tree(b,p.x,p.y,p.z,1.3+rng()*.7,rng,2.3+rng()*.7)
    }
    for(const [q,a,z] of [[20,6,300],[37,4,142],[20,330,387],[22,456,557],[39,508,554]]){
      for(let t=a;t<z;t+=6+rng()*4){
        const p=point(t,q+rng()*1.5,-.66)
        tree(b,p.x,p.y,p.z,4.28+rng()*3.76,rng,3.51+rng()*2.78)
      }
    }
  }
  for(let t=4;t<356;t+=42){
    block(b,'steel',t,17.64,2.86,.103,7.14,.103,0x868a86)
    block(b,'base',t,17.06,6.31,1.24,.115,.141,zinc)
    block(b,'lamp',t,16.66,6.23,.49,.054,.128,0xddcfad)
  }
}
export function gaehwa(b:Batch,st:Platform,gap:number,f:number,labels:Labels,bench:(d:number,x:number,s:number)=>void){
  yardMaterials(b)
  landscape(b,st)
  const lead=gimpoLead(b.course.dir)
  tracks(b,fan,b.frame(st.d+b.course.dir*lead.end).y-level(headshunt[0][0]))
  scissors(b,st)
  // Finish the platform slab ends and fill the seam between each shoulder
  // and the depot gravel. All offsets here are relative to the running rails.
  const dir=b.course.dir,a=st.d+Math.min(-96*dir,396*dir),z=st.d+Math.max(-96*dir,396*dir)
  const ballastKey=ballast(b.kit),rng=random(120)
  for(const s of [-1,1]){
    const rail=(d:number)=>s<0?0:gapAt(b.course,d)
    b.sweep(ballastKey,a,z,[[s*1.66,-.292],[s*2.1,-.323],[s*2.97,-.367],[s*3.47,-.51]],0xb5a695,1.7,2,rail)
    for(let t=8;t<390;t+=.54+rng()*.78){
      const d=st.d+dir*t
      if(s===-dir&&t>328&&t<382)continue
      if(rng()>.48)grassClump(b,d,rail(d)+s*(2.8+rng()*.37),-.374,.09+rng()*.25,rng)
    }
  }
  depot(b)
  stabled(b,sidings[0])
  stabled(b,sidings[5])
  shelter(b,st,gap/2,f,labels,bench)
  concourse(b,st,gap/2,f,labels)
  lobby(b,st,gap/2)
}
