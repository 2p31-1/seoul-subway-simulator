// three.js의 수학과 도형. 입력은 씨앗이 정해진 난수다.
import * as T from 'three'
import {mergeGeometries} from 'three/addons/utils/BufferGeometryUtils.js'
import {random} from '../../../src/scene/geometry.ts'
const draw=(seed,n,size=1)=>{const r=random(seed);return Array.from({length:n},()=>(r()-.5)*2*size)}
const orders=['XYZ','YXZ','ZXY','ZYX','YZX','XZY']
const solids={
  box:[T.BoxGeometry,[1,2,3],[],[.3,.7,1.1,2,3,4],[1,1,-1]],plane:[T.PlaneGeometry,[],[2,.5,3,2]],
  cylinder:[T.CylinderGeometry,[.5,.5,1,10,1],[0,.4,1.2,7,2],[.3,.2,2,28,3,1],[1,1,1,5,1,0,.4,2.2]],cone:[T.ConeGeometry,[.4,1,6],[]],
  sphere:[T.SphereGeometry,[],[.7,8,6],[1,9,5,.3,2,.2,1.1]],torus:[T.TorusGeometry,[],[.6,.05,6,20,3]],circle:[T.CircleGeometry,[],[.4,9,.1,3]],
  ring:[T.RingGeometry,[],[.2,.5,11,3]]}
const list={}
for(const [name,[make,...args]] of Object.entries(solids))args.forEach((a,i)=>{
  list[name+i]=()=>({input:a,output:new make(...a.map((v,k)=>name==='cylinder'&&k===5?!!v:v))})
})
const curve=new T.CatmullRomCurve3([[0,0,0],[1,2,.5],[3,1,-1],[5,4,2]].map(p=>new T.Vector3(...p)))
const outline=()=>{const s=new T.Shape();s.moveTo(-1,-1);s.lineTo(1.4,-1);s.bezierCurveTo(1.6,0,1.2,.8,.7,1.1);s.quadraticCurveTo(0,1.6,-1,1);s.absarc(-.9,0,.4,Math.PI/2,-Math.PI/2,true)
  const h=new T.Path();h.absarc(.2,.1,.35,0,Math.PI*2,false);s.holes.push(h);return s}
const big=()=>{const s=new T.Shape(),r=random(77);for(let i=0;i<120;i++){const a=i/120*Math.PI*2,k=1+r()*.8;s[i?'lineTo':'moveTo'](k*Math.cos(a),k*Math.sin(a))}
  for(const x of [-.4,.1]){const h=new T.Path();h.moveTo(x,0);h.lineTo(x+.2,0);h.lineTo(x+.2,.2);h.lineTo(x,.2);s.holes.push(h)};return s}
export default {
  ...list,
  random:()=>({input:{seed:-77},output:draw(-77,50)}),
  matrices:()=>{
    const input=draw(5,400,3).reduce((a,v,i)=>(i%10?a.at(-1).push(v):a.push([v]),a),[])
    return {input,output:input.map((v,i)=>{
      const e=new T.Euler(v[0],v[1],v[2],orders[i%6]),q=new T.Quaternion().setFromEuler(e),m=new T.Matrix4().compose(new T.Vector3(v[3],v[4],v[5]),q,new T.Vector3(v[6],v[7],v[8]))
      const p=new T.Vector3(),q2=new T.Quaternion(),s=new T.Vector3();m.decompose(p,q2,s)
      const a=new T.Vector3(v[0],v[3],v[6]),b=new T.Vector3(v[1],v[4],v[7])
      return [m,q,new T.Matrix4().makeRotationFromEuler(e),new T.Euler().setFromQuaternion(q,orders[(i+1)%6]),p,q2,s,m.clone().invert(),
        new T.Matrix3().getNormalMatrix(m),new T.Quaternion().setFromUnitVectors(a.clone().normalize(),b.clone().normalize()),
        q.clone().slerp(q2,.3),new T.Matrix4().lookAt(a,b,new T.Vector3(0,1,0)),a.clone().applyMatrix4(m),a.clone().applyQuaternion(q),a.angleTo(b),a.distanceTo(b),
        new T.Matrix4().makeRotationAxis(a.clone().normalize(),v[9]),m.clone().multiply(new T.Matrix4().makeRotationY(v[9])),
        new T.Box3(new T.Vector3(-1,-2,-3),new T.Vector3(1,1,2)).applyMatrix4(m),new T.Sphere(a,Math.abs(v[9])).union(new T.Sphere(b,.4)).applyMatrix4(m)]
    })}
  },
  colors:()=>{
    const input=['#f0ad26','#fa3','rgb(12,200,7)','hsl(200,40%,30%)','orange','Tomato']
    return {input,output:[...input.map(s=>new T.Color(s)),...[0xb3b4ae,0x010203,0xffffff].map(h=>new T.Color(h).multiplyScalar(.7)),
      new T.Color(0x336699).offsetHSL(.1,.1,-.05),new T.Color(0x336699).lerp(new T.Color(0xffcc00),.35),'#'+new T.Color(.3,.02,.9).getHexString()]}
  },
  curve:()=>({input:null,output:[curve.getPoints(40),curve.getSpacedPoints(33),curve.getTangentAt(.37),curve.getLength()]}),
  tube:()=>({input:null,output:new T.TubeGeometry(curve,24,.2,7,false)}),
  lathe:()=>({input:null,output:new T.LatheGeometry([[0,-.5],[.3,-.4],[.5,.2],[.1,.6]].map(p=>new T.Vector2(...p)),13)}),
  icosahedron:()=>({input:null,output:[0,1,2].map(d=>new T.IcosahedronGeometry(.7,d))}),
  octahedron:()=>({input:null,output:[0,1].map(d=>new T.OctahedronGeometry(1.2,d))}),
  shape:()=>({input:null,output:[new T.ShapeGeometry(outline()),new T.ShapeGeometry(big(),9)]}),
  extrude:()=>({input:null,output:[new T.ExtrudeGeometry(outline(),{depth:2,steps:3,bevelEnabled:false,curveSegments:9}),
    new T.ExtrudeGeometry(outline(),{depth:.5,bevelThickness:.1,bevelSize:.05,bevelSegments:2}),new T.ExtrudeGeometry(big(),{depth:1,bevelEnabled:false})]}),
  moved:()=>({input:null,output:[new T.CylinderGeometry(.3,.4,2,9).translate(3,1,-2).rotateX(.7).scale(1,2,.5).rotateY(1.1),
    new T.BoxGeometry(1,2,3).toNonIndexed(),(g=>{g.computeVertexNormals();return g})(new T.SphereGeometry(1,9,7).scale(1,2,3)),
    mergeGeometries([new T.BoxGeometry(),new T.SphereGeometry(1,5,4)].map(g=>(g.clearGroups(),g)))]})
}
