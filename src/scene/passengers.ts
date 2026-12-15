import * as T from 'three'
import {mergeGeometries} from 'three/addons/utils/BufferGeometryUtils.js'
import type {Simulation} from '../simulation.ts'
import type {Train} from '../train/index.ts'
import {seatDensity,seatPlan} from '../train/seated-load.ts'
import {Boarding,type Rider} from './boarding.ts'
import {hasLongBench,lightRailProfile,mouldedSeat,saloonProfile} from '../train/saloon-profile.ts'
import {lineFiveBench} from '../train/line5.ts'
import {airportBench} from '../train/airport-interior.ts'

type Point=[number,number,number]
const clothes=[0x303342,0xb1a392,0x637887,0x272729,0x792938,0xebe2ce,0x36433c,0x353941]
const jeans=[0x303039,0x2e405c,0x26252c,0x252830,0x484445,0x505560,0x4a5f78,0x282832]
const skin=[0xd99f7a,0xe1b295,0xeab99c,0xd3a388]
const black=0x18171d
const tau=2*Math.PI

// Each outfit/pose is one indexed mesh. Local origin at floor, looking +Z.
// Cross-sections keep jacket shoulders, hips and knees distinct in profile.
function commuter(id:number,sitting:boolean){
  const parts:T.BufferGeometry[]=[]
  const jacket=clothes[id],trousers=jeans[id],face=skin[id%4],long=id%3===1
  const hair=id===6?0x555053:id%2?0x291d1b:0x161419
  function part(g:T.BufferGeometry,color:number){
    const rgb=new T.Color(color)
    const colors=new Float32Array(g.attributes.position.count*3)
    for(let i=0;i<colors.length;i+=3)rgb.toArray(colors,i)
    g.setAttribute('color',new T.BufferAttribute(colors,3));g.deleteAttribute('uv');parts.push(g)
  }
  const oval=(c:number,[x,y,z]:Point,w:number,h:number,d:number,angle=0)=>
    part(new T.SphereGeometry(1,12,9).scale(w/2,h/2,d/2).rotateX(angle).translate(x,y,z),c)
  const panel=(c:number,[x,y,z]:Point,w:number,h:number,d:number,angle=0)=>
    part(new T.BoxGeometry(w,h,d).rotateX(angle).translate(x,y,z),c)
  function limb(c:number,start:Point,end:Point,r:number,s:number){
    const from=new T.Vector3(...start),to=new T.Vector3(...end),delta=to.clone().sub(from)
    const g=new T.CylinderGeometry(s,r,delta.length(),10)
    g.applyQuaternion(new T.Quaternion().setFromUnitVectors(new T.Vector3(0,1,0),delta.normalize()))
    part(g.translate(...from.lerp(to,.5).toArray()),c)
  }
  const hip=sitting?.528:.893
  const lean=sitting?.056+(id%4)*.014:.016,phone=id%4!==0&&id!==5
  const head=hip+.685,z=lean+(phone?.074:.012)
  // Fitted outerwear, collar, seam, scarf.
  const points:number[]=[],index:number[]=[]
  for(const [h,w,r,f] of [[-.065,.14,.083,0],[-.03,.183,.123,0],[.08,.18,.13,.005],[.23,.163,.119,.014],[.41,.192,.125,0],[.49,.205,.108,0],[.54,.128,.091,0],[.55,.052,.053,0]]){
    const first=points.length/3
    for(let n=0;n<16;n++){
      const a=n*tau/16,k=first+n,j=first+(n+1)%16
      points.push(w*Math.sin(a),hip+h,r*Math.cos(a)+f+lean*h*2)
      if(first)index.push(k-16,j-16,j,j,k,k-16)
    }
  }
  const coat=new T.BufferGeometry()
  coat.setAttribute('position',new T.Float32BufferAttribute(points,3));coat.setIndex(index);coat.computeVertexNormals()
  part(coat,jacket)
  limb(face,[0,hip+.49,lean],[0,head-.04,z],.06,.055)
  oval(id%2?0xccc4b5:0x252229,[0,hip+.525,lean],.19,.077,.178)
  limb(0x55565a,[0,hip+.072,.135],[0,hip+.46,.119+lean],.003,.003)
  // Pitch all the facial features together when looking down at a phone.
  const first=parts.length
  // A single smooth surface from jaw to brow keeps the chin from intersecting the cheeks.
  const skull=new T.SphereGeometry(1,20,14)
  const vertices=skull.attributes.position
  for(let i=0;i<vertices.count;i++){
    const x=vertices.getX(i),y=vertices.getY(i),depth=vertices.getZ(i)
    const jaw=Math.min(1,Math.max(0,-y-.16)/.84)
    vertices.setXYZ(i,x*(.083-jaw*.018),head+y*.114,z+depth*(.096-jaw*.023)+.059*jaw*jaw)
  }
  skull.computeVertexNormals()
  part(skull,face)
  oval(hair,[0,head+.032,z-.035],.19,.228,.192)
  oval(hair,[-.011,head+.074,z+.035],.181,.12,.151,-.19)
  if(long)oval(hair,[0,head-.072,z-.109],.224,.347,.119,.21)
  const mask=id===1||id===5,glasses=id===2||id===5||id===6
  if(mask){
    // Pleated mask wrapped under the jaw and tied behind the ears.
    const v:number[]=[],f:number[]=[]
    for(let row=0;row<5;row++){
      const h=[-.108,-.087,-.062,-.039,-.017][row]
      for(let col=0;col<=10;col++){
        const u=(col-5)/5,lift=Math.abs(u),i=v.length/3
        v.push(u*.076,head+h+(.046-row*.015)*lift,z+[.058,.09,.103,.107,.107][row]-(.048+row*.007)*lift**1.65)
        if(row&&col)f.push(i-12,i-11,i,i,i-1,i-12)
      }
    }
    const g=new T.BufferGeometry()
    g.setAttribute('position',new T.Float32BufferAttribute(v,3));g.setIndex(f);g.computeVertexNormals()
    part(g,0xe5e6e5)
    for(const s of [-1,1])for(const y of [-.062,-.032])
      limb(0xf3eee8,[s*.075,head+y,z+.03],[s*.085,head-.009,z-.011],.0015,.0015)
  }else{
    oval(face,[0,head-.028,z+.094],.023,.043,.023,.36)
    oval(0x975749,[0,head-.061,z+.085],.038,.004,.006)
  }
  if(glasses)limb(black,[-.011,head,z+.104],[.011,head,z+.104],.002,.002)
  for(const s of [-1,1]){
    oval(face,[s*.083,head-.016,z],.025,.052,.031)
    oval(hair,[s*.079,head+.031,z-.012],.033,.125,.119,.1)
    oval(black,[s*.033,head-.006,z+.088],.022,.006,.009)
    oval(hair,[s*.036,head+.012,z+.085],.04,.006,.009)
    if(glasses){
      part(new T.TorusGeometry(.025,.0018,4,15).scale(1.1,.81,1)
        .rotateY(s*.22).translate(s*.036,head-.007,z+.099),id===6?0x938669:black)
      limb(black,[s*.063,head,z+.092],[s*.084,head+.006,z],.002,.002)
    }
    if(id===3||id===6){
      oval(hair,[s*.045,head+.066,z+.059],.104,.07,.103,s*.23)
      oval(hair,[s*.074,head+.036,z+.046],.045,.073,.079)
    }
  }
  for(const g of parts.slice(first)){
    g.translate(0,-head,-z).rotateX(phone?.37:.034).rotateY([-.21,.08,-.1,.025,.29,-.05,.06,.14][id]).translate(0,head,z)
  }
  for(const s of [-1,1]){
    const a:Point=[s*.18,hip+.448,lean]
    const b:Point=[s*.196,hip+.181,lean+.056]
    const c:Point=phone?[s*.051,hip+.299,lean+.259]:sitting?[s*.076,hip+.109,.308]:[s*.199,hip-.092,.083]
    oval(jacket,a,.134,.153,.162)
    limb(jacket,a,b,.074,.058);oval(jacket,b,.123,.128,.131)
    limb(jacket,b,c,.061,.039);oval(face,c,.054,.097,.063,.3)
    if(phone){
      oval(face,[s*.038,c[1]+.021,c[2]-.006],.024,.051,.028,.52)
      for(let i=0;i<3;i++)oval(face,[s*.032,c[1]-.027+i*.015,c[2]+.023+i*.006],.046,.014,.018,.4)
    }
    const knee:Point=[s*.098,.491,sitting?.374:.037],foot:Point=[s*.101,.118,sitting?.328:.015*s]
    limb(trousers,[s*.084,hip,0],knee,.098,.077)
    oval(trousers,knee,.156,.164,.152)
    limb(trousers,knee,foot,.075,.057)
    const shoe=id%3?0x262530:0xe5e3db
    oval(shoe,[foot[0],.09,foot[2]],.12,.14,.142)
    oval(shoe,[foot[0],.062,foot[2]+.053],.125,.087,.272)
    oval(0xb4b3ae,[foot[0],.023,foot[2]+.055],.127,.04,.276)
  }
  if(phone){
    panel(black,[0,hip+.32,lean+.27],.082,.155,.013,.49)
    panel(0x96adb7,[0,hip+.32,lean+.262],.072,.14,.002,.49)
  }
  if(!sitting&&id%2){
    oval(0x37383e,[0,hip+.26,-.136],.35,.477,.195)
    for(const s of [-1,1])limb(0x444249,[s*.125,hip+.515,.059],[s*.14,hip+.145,.088],.019,.015)
  }
  const merged=mergeGeometries(parts)
  for(const p of parts)p.dispose()
  if(!sitting){
    // Opposing strides and a small lift of the trailing shoe. Instance
    // weights keep people out of step without cloning the eight outfits.
    const p=merged.attributes.position
    const [stride,left,right]=[0,1,2].map(()=>new Float32Array(p.count*3))
    for(let i=0;i<p.count;i++){
      const leg=Math.max(0,1-p.getY(i)/hip),side=Math.sign(p.getX(i))
      stride[3*i+2]=side*.25*leg
      const lift=side<0?left:right
      lift[3*i+1]=.07*leg
    }
    merged.morphTargetsRelative=true
    merged.morphAttributes.position=[stride,left,right].map(a=>new T.BufferAttribute(a,3))
  }
  return merged
}

const mat=new T.Matrix4(),scale=new T.Vector3(),turn=new T.Quaternion(),up=new T.Vector3(0,1,0)
const point=new T.Vector3(),destination=new T.Vector3()
export class Passengers {
  private scene:T.Scene
  private material=new T.MeshStandardMaterial({vertexColors:true,roughness:.88})
  private people=new Map<number,T.InstancedMesh>()
  private boarding=new Boarding()
  private last=''
  private lastMovement=-1
  constructor(scene:T.Scene){this.scene=scene}
  private add(id:number,seated:boolean,yaw:number,h:number,standing=false,stride=0,lift=0){
    const key=id+(seated?8:standing?16:0)
    let mesh=this.people.get(key)
    if(!mesh){
      const geometry=seated?undefined:standing?this.people.get(id)?.geometry:this.people.get(id+16)?.geometry
      mesh=new T.InstancedMesh(geometry??commuter(id,seated),this.material,64)
      if(!seated){
        mesh.morphTargetInfluences=[0,0,0]
        mesh.setMorphAt(0,mesh) // Allocate the texture at full capacity.
      }
      mesh.count=0;mesh.instanceMatrix.setUsage(T.DynamicDrawUsage)
      mesh.name=seated?'객실 승객':standing?'입석 승객':'승강장 승객'
      mesh.receiveShadow=true
      this.people.set(key,mesh)
    }
    if(mesh.count>=64)return
    if(mesh.morphTexture){
      mesh.morphTargetInfluences![0]=stride
      mesh.morphTargetInfluences![1]=Math.max(0,-lift)
      mesh.morphTargetInfluences![2]=Math.max(0,lift)
      mesh.setMorphAt(mesh.count,mesh)
    }
    mat.compose(point,turn.setFromAxisAngle(up,yaw),scale.set(.98,h,1))
    mesh.setMatrixAt(mesh.count++,mat)
  }
  update(t:Train,s:Simulation,car:number,eye:T.Vector3,enabled:boolean){
    const c=s.course,st=c.nearest(s.position)
    const hour=Math.floor((s.plan.service?s.serviceTime:s.environmentStart/1000+32400+s.elapsed)/3600)%24
    const peak=hour===7||hour===8||hour===18||hour===19
    const empty=hour<5||hour===23
    // The Seoul express bypasses all nine Guro platform faces.
    const bypass=st.stop?.code==='141'&&c.track.han?.road==='main'
    const near=!bypass&&Math.abs(st.d-s.position)<st.half+c.halfTrain+85
    // Simulation.arrive snaps to the stop marker. A changed train position
    // can leave the same boarding revision visible for several frames.
    const aligned=s.current===st&&s.position===st.d&&!s.speed
    const density=seatDensity(hour)
    const movement=this.boarding.update(s,st,t.cars.length*t.doors.length,density)
    const carBody=t.cars[car]
    // Seated instances inherit the bogie yaw, body roll and vertical movement.
    // Rebuild their matrices only on a change of seat, view or station.
    const local=point.copy(eye)
    carBody.worldToLocal(local)
    const inside=Math.abs(local.x)<t.width/2&&Math.abs(local.z)<t.length/2
    const ex=inside?Math.round(local.x*10):0,ez=inside?Math.round(local.z*10):0
    const token=enabled?[car,st.index,near,aligned,peak,empty,inside,ex,ez].join('/'):'off'
    const rebuild=this.last!==token
    if(!rebuild&&this.lastMovement===movement)return
    this.last=token;this.lastMovement=movement
    for(const [id,m] of this.people)if(rebuild||id<8||id>=16){m.count=0;m.visible=false}
    if(!enabled)return
    const spec=c.line.train
    const bench=spec.code==='Ke'?airportBench:saloonProfile(spec)??lightRailProfile(spec.code)
    // Leave a gap at the player's seat and at the vertical handrails.
    const nextSeat=seatPlan(car,density)
    if(rebuild)for(const sign of [-1,1])for(let j=1;j<t.doors.length;j++){
      const edge=spec.doorWidth*.5+.088
      const a=t.doors[j-1]+edge,b=t.doors[j]-edge
      const mid=(a+b)/2
      if(!hasLongBench(spec.code,sign,mid,car===t.cars.length-1))continue
      const five=spec.code==='K5'?lineFiveBench(a,b):undefined
      const count=five?.length??bench?.count??Math.min(6,Math.floor((b-a)/.438))
      const pitch=bench?.pitch??(b-a)/count
      for(let k=0;k<count;k++){
        const z=five?(five[k].from+five[k].to)/2:spec.code==='K3'?mouldedSeat(spec,sign,mid,k).z:
          mid+(k-(count-1)/2)*pitch
        const occupant=nextSeat(!!bench||!!five||Math.abs(z)>=.31)
        if(!occupant)continue
        point.set(sign*(t.width/2-.398),t.floor,z)
        const id=(occupant.style+(sign>0?2:0)+k)%8,h=occupant.height
        if(!inside||Math.hypot(point.x-ex*.1,z-ez*.1)>.62)this.add(id,true,-sign*Math.PI/2,h)
      }
    }
    const sign=c.doorSide(st)
    for(const [i,d] of this.boarding.doors.entries()){
      const coach=Math.floor(i/t.doors.length),dz=t.doors[i%t.doors.length]
      const distance=st.d+c.halfTrain-(coach+.5)*t.length-dz
      const slot=dz+Math.sign(dz||1)*.74
      // q goes from the standing place through the centre of the door
      // to the platform. Keep the queue clear of the outward path.
      const show=(person:Rider,q:number,lane:number,leaving:boolean)=>{
        // Interpolating between separated doorways would put riders in the
        // track bed. Keep unfinished walkers at their point of departure.
        if(!aligned&&q>0&&q<1)q=leaving?0:1
        if(!q){
          if(coach!==car)return
          point.set(.03,t.floor,slot)
          if(!inside||Math.hypot(point.x-ex*.1,slot-ez*.1)>.56)
            this.add(person.id,false,(person.id%2?1:-1)*1.4,person.height,true)
          return
        }
        if(!near)return
        const p=c.place(distance+lane*1.03,sign*(st.edge+(leaving?1.74:1.04)),t.floor-.026)
        let yaw=p.yaw+sign*(leaving?1:-1)*(Math.PI/2+lane*.64)
        let stride=0,lift=0
        if(q===1)point.set(p.x,p.y,p.z)
        else{
          const body=t.cars[coach],f=q*q*(3-2*q)
          const a=Math.min(1,f*2),b=Math.max(0,f*2-1)
          point.set(sign*a*t.width/2,t.floor,dz+(slot-dz)*(1-a)**2)
          body.localToWorld(point)
          destination.set(p.x,p.y,p.z)
          // Move away from the centreline only after clearing the screen doors.
          point.lerp(destination,b)
          const step=(leaving?q:1-q)*Math.PI*5
          stride=Math.sin(step)
          lift=Math.cos(step)*Math.min(1,10*q,10*(1-q))
          point.y+=.014*stride*stride
          const heading=sign*(leaving?1:-1)*(Math.PI/2+Math.sign(slot-dz)*(1-a)*.66+lane*b*.64)
          const delta=(person.id%2?1:-1)*1.4-heading
          yaw=body.rotation.y+heading+Math.atan2(Math.sin(delta),Math.cos(delta))*Math.max(0,1-5*q)
          if(inside&&coach===car&&Math.hypot(eye.x-point.x,eye.z-point.z)<.35)return
        }
        this.add(person.id,false,yaw,person.height,false,stride,lift)
      }
      if(d.aboard)show(d.aboard,d.out,0,true)
      if(d.entering)show(d.entering,1-d.into,d.lane,false)
      if(d.waiting)show(d.waiting,1,-d.lane,false)
    }
    for(const [id,m] of this.people)if(m.count){
      if(!rebuild&&id>=8&&id<16)continue
      const parent=id>=8?carBody:this.scene
      if(m.parent!==parent)parent.add(m)
      m.visible=true;m.instanceMatrix.needsUpdate=true;m.computeBoundingSphere()
      if(m.morphTexture)m.morphTexture.needsUpdate=true
    }
  }
  dispose(){
    const geometries=new Set<T.BufferGeometry>()
    for(const m of this.people.values()){m.removeFromParent();geometries.add(m.geometry);m.dispose()}
    for(const g of geometries)g.dispose()
    this.people.clear();this.material.dispose()
  }
}
