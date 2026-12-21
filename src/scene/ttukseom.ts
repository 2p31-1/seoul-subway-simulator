import * as T from 'three'
import {random,type Batch} from './geometry.ts'
import {tree} from './seoul-facades.ts'
import {lampPool} from './street-finish.ts'
import {bikeRack} from './park-bikes.ts'
import {roadBody} from './road-models.ts'
import {canvasMap} from './materials.ts'
import {vergeLand} from './verge.ts'
import {mix,smoothstep} from '../lines.ts'

// The 64 m raster includes the top of the ramps as well as the water.
// Lower the park below the ramps, keeping the bank, the swimming pools
// and the riverside plaza on a common terrace. Its height is an estimate.
export function ttukseomGround(x:number,z:number,h:number,shore:number){
  if(x<7000||x>8450||z<3620||z>4340||shore<=8||!Number.isFinite(shore))return h
  // Start the fall to the terrace at the park access lane, not at the
  // expressway. Otherwise a five-metre air gap opens below road 85960686.
  const north=3659+(x-7100)*.302
  const inside=smoothstep(7000,7190,x)*(1-smoothstep(8260,8450,x))
    *smoothstep(north,north+45,z)*(1-smoothstep(246,298,shore))
  const rise=Math.min(1,(shore-8)/22)
  return mix(h,6.5+3.5*rise,inside)
}

type Point=[number,number]
type Height=(x:number,z:number)=>number
const tau=Math.PI*2
// OSM 596546874, 586051153 and 367062779. The red path runs inside
// the bank. 552615435 and 1200996059 are the separate pedestrian paths.
const bike:Point[]=[[7158,3700],[7232,3749],[7305,3803],[7362,3841],[7396,3861],[7510,3922],[7631,3994],[7651,4011],[7690,4029],[7750,4052],[7789,4072],[7870,4105],[7965,4139],[8181,4205],[8350,4249]]
const back:Point[]=[[7232,3749],[7275,3761],[7510,3832],[7573,3856],[7606,3861],[7646,3854],[7671,3852],[7689,3853],[7719,3859],[7732,3864],[7760,3885],[7775,3902],[7791,3925],[7824,3940],[7846,3948],[7878,3952],[7942,3949],[8004,3950],[8033,3954],[8099,3970],[8153,3987],[8175,3999],[8207,4027],[8240,4068],[8255,4082],[8269,4091],[8287,4099],[8350,4118]]
const promenade:Point[]=[[7320,3816],[7318,3819],[7379,3856],[7464,3903],[7622,3993]]
const stationPath:Point[]=[[7554,3944],[7604,3974],[7638,3989],[7732,4036],[7782,4059],[7967,4131],[8009,4152]]
// Landward ends of the gangways at the Hangang Bus terminal, OSM
// 1419166022/23. Walkers cross the cycleway to reach stationPath.
const landings:Point[]=[[7827,4093],[7843,4099]]
const parking:Point[]=[[7884,3927],[7917,3923],[7962,3928],[8010,3940]]
const paths:Point[][]=[
  [[7253,3761],[7294,3770],[7477,3827],[7576,3863]],
  [[7593,3968],[7611,3924],[7621,3910],[7632,3902],[7633,3895]],
  [[7632,3990],[7629,3962],[7631,3944],[7640,3924],[7657,3904]],
  [[7698,3871],[7682,3886],[7674,3902],[7672,3919],[7679,3941],[7685,3949],[7704,3958],[7726,3959],[7746,3952],[7751,3943],[7754,3931],[7745,3910]],
  [[7852,3949],[7879,3963],[8014,4008],[7965,4139]],
  [[8085,4030],[8014,4008],[8033,3954]],
  [[8234,4082],[8164,4164],[8152,4196]],
  [[8211,4171],[8342,4224]]
]
// The bank facing follows the open water edge of OSM relation 152336.
// Keep the lower paved promenade inside this line, away from the ferries.
const bank:Point[]=[[7140,3720.2],[7397,3890.9],[7419.7,3901.5],[7598.8,4004.4],[7653.2,4030.8],[7741.5,4068],[7779.3,4088.4],[8029.2,4180.4],[8142.4,4214.3],[8314.4,4258.1],[8360,4268.6]]
// Western part of OSM park 172203046, trimmed to the photographed
// bank. Some WorldCover crop pixels here would add paddy embankments.
const lawn:Point[]=[
  [7141,3716],[7177,3640],[7447,3744],[7561,3783],[7711,3835],[7767,3836],
  [7850,3871],[8031,3932],[8116,3965],[8197,3981],[8360,4039],
  ...bank.toReversed().map(([x,z]):Point=>[x,z-3])
]
export function ttukseomPark(x:number,z:number){
  if(x<7140||x>8360||z<3640||z>4266)return false
  let inside=false
  for(let i=0,j=lawn.length-1;i<lawn.length;j=i++){
    const [a,b]=lawn[i],[u,w]=lawn[j]
    if((b>z)!==(w>z)&&x<a+(z-b)*(u-a)/(w-b))inside=!inside
  }
  return inside
}
// OSM 174866925, 807013767, 1101935754/55, 1103222085. The lazy
// river was aligned to the three footbridges using the June 2025 aerial.
const pool:Point[]=[[7837,3950],[7795,4060],[7966,4125],[8005,4024],[7992,4019],[7996,4010]]
const adult:Point[]=[
  [7868,4053],[7868.8,4055.4],[7876.7,4078],[7877.2,4079.4],[7878.5,4079.2],
  [7894.1,4077.2],[7895.7,4077],[7895.8,4075.4],[7896.6,4055.7],[7896.7,4053.8],
  [7899,4054.6],[7905,4054],[7910,4048],[7904,4038],[7903,4024],[7899,4020],
  [7883,4020],[7868,4012],[7860,4012],[7846,4027],[7837,4029],[7826,4027],
  [7821,4035],[7824,4036],[7832,4044],[7836,4045],[7846,4040],[7853,4041],[7862,4050]
]
const child:Point[]=[[7907,4002],[7903,4015],[7906,4018],[7910,4020],[7929,4015],[7936,4016],[7944,4013],[7930,4007],[7909,4001]]
const current:Point[]=[[7832,4018],[7825,4011],[7830,3998],[7837,3993],[7839,3981],[7842,3974],[7848,3971],[7855,3971],[7862,3977],[7872,3984],[7884,3984],[7893,3983],[7899,3989],[7901,3996],[7897,4007],[7889,4009],[7882,4008],[7876,4004],[7870,3999],[7860,3999],[7852,4002],[7846,4012],[7839,4017]]
const parasols:Point[][]=[
  [[7817,4040],[7835,4053],[7847,4046],[7867,4057]],
  [[7827,3984],[7836,3968],[7854,3963],[7880,3978]],
  [[7916,4078],[7926,4054],[7922,4042],[7913,4030]],
  [[7945,4020],[7940,4032],[7934,4041]]
]

/** Walk continuous chainage so signs, planting and benches keep their
 * spacing around bends instead of doubling up along the shorter links. */
function along(points:Point[],spacing:number,place:(x:number,z:number,a:number,i:number)=>void){
  let d=spacing/2,n=0
  for(let i=1;i<points.length;i++){
    const [x,z]=points[i-1],dx=points[i][0]-x,dz=points[i][1]-z
    const l=Math.hypot(dx,dz)
    for(;d<l;d+=spacing)place(x+dx*d/l,z+dz*d/l,Math.atan2(dz,dx),n++)
    d-=l
  }
}

// Seoul landscape archive 05F01303Ba6000 (inside the loop) and
// 07F01201Ac80000변화 (riverbank). Estimated footprints keep the beds
// clear of the station walk, the cycle lane and the stepped crossing.
const galleryBeds:Point[][]=[
  [[7709,3947],[7716,3933],[7723,3945],[7715,3945]],
  [[7727,3943],[7721,3931],[7736,3936],[7741,3946]],
  [[7712,3952],[7726,3949],[7738,3950]],
  [[7691,4022],[7701,4026],[7715,4032]],
  [[7694,4026],[7704,4030],[7714,4034]]
]

// Compress the long oblique footprint into a single texture. Reducing
// the shear in UV space avoids allocating most of the map to open water.
const west=7104,north=3456,width=1280,height=384,shear=.43
function parkMap(ctx:CanvasRenderingContext2D,w:number,h:number){
  const rx=w/width,rz=h/height
  ctx.setTransform(rx,-shear*rz,0,rz,-west*rx,(west*shear-north)*rz)
  ctx.lineJoin='round'
  ctx.lineCap='round'
  const line=(points:Point[],color:string,breadth=0,loop=false)=>{
    ctx.beginPath()
    for(const [x,z] of points)ctx.lineTo(x,z)
    if(loop)ctx.closePath()
    if(breadth){
      ctx.strokeStyle=color;ctx.lineWidth=breadth;ctx.stroke()
    }else{
      ctx.fillStyle=color;ctx.fill()
    }
  }
  const oval=(x:number,z:number,r:number,fill:string,ry=r)=>{
    ctx.fillStyle=fill;ctx.beginPath();ctx.ellipse(x,z,r,ry,0,0,tau);ctx.fill()
  }
  const rng=random(174866925)
  line(lawn,'#69783f')
  ctx.save();ctx.clip()
  for(let i=0;i<6500;i++){
    const x=west+rng()*width,z=north+shear*(x-west)+rng()*height
    oval(x,z,1+rng()*14,['#3c58122e','#85764121','#25481d20','#bbb96520'][i%4],1+rng()*10)
  }
  ctx.restore()
  const walk='#a09a88',paving='#a7a79f',stripe='#f8f4df'
  // OSM 552615436 station forecourt and small surface parking bays.
  line([[7732,4036],[7751,3991],[7776,3900],[7792,3872],[7816,3858],[7802,3899],[7829,3907],[7835,3887],[7845,3876],[7878,3884],[7855,3949],[7881,3959],[7878,3966],[7837,3950],[7793,4064]],paving)
  line([[7618,3812],[7604,3854],[7645,3849],[7698,3849],[7734,3862],[7763,3884],[7776,3900],[7792,3872],[7816,3858],[7767,3838],[7696,3838]],'#737169')
  line([[7862,3935],[7913,3942],[8007,3945],[8034,3947],[8035,3943],[7963,3924],[7915,3918],[7880,3923]],'#777774')
  for(const path of [
    [[7616,3846],[7665,3841],[7697,3844]],[[7796,3856],[7778,3890]],
    parking
  ] as Point[][])along(path,2.6,(x,z,a)=>line([[x,z],[x-5*Math.sin(a),z+5*Math.cos(a)]],stripe,.24))
  for(const path of paths)line(path,walk,3.4)
  line([[7694,3952],[7698,3936],[7698,3913],[7674,3902]],paving,6)
  oval(7698,3935,8,paving)
  for(const [x,z] of [[7310,3784],[7332,3796],[7353,3804],[7398,3822],[7431,3838]]){
    line([[x-10,z+16],[x+10,z-16]],paving,2.8)
  }
  for(const bed of galleryBeds){
    line(bed,'#807546',3.2)
    line(bed,'#55672e',2.1)
  }
  // Grassy terraces and circular music fountain at the river stage.
  line([[8054,3985],[8171,4010],[8150,4140],[8178,4205],[8016,4155],[8058,4120]],'#a59e89')
  line([[8060,4059],[8112,4059],[8160,4074],[8144,4128],[8102,4118],[8062,4117]],'#779247')
  for(const arc of [
    [[8060,4061],[8102,4061],[8134,4067],[8159,4076]],
    [[8061,4081],[8081,4077],[8104,4076],[8134,4080],[8156,4088]],
    [[8061,4091],[8102,4089],[8123,4092],[8151,4101]],
    [[8061,4100],[8092,4101],[8115,4106],[8147,4116]],
    [[8062,4116],[8094,4115],[8122,4119],[8144,4125]]
  ] as Point[][])line(arc,paving,2.5)
  for(const r of [24,22,16,15,14])oval(8109,4033,r,r%2?'#726c61':paving)
  for(let i=0;i<5;i++){
    const a=tau*i/5
    line([[8109,4033],[8109+Math.cos(a)*14,4033+Math.sin(a)*14]],'#736c62',.75)
  }
  for(let i=0;i<6;i++){
    const arc:Point[]=[]
    for(let j=0;j<=24;j++){
      const a=-1.28+j*.094
      arc.push([8100+(9+i*6.7)*Math.sin(a),4181-(9+i*6.7)*Math.cos(a)])
    }
    line(arc,i%2?'#969382':paving,6.8)
  }
  line([[8208,3993],[8334,4035],[8337,4040],[8334,4046],[8307,4050],[8288,4049],[8264,4044],[8241,4034],[8221,4021],[8208,4009],[8203,4003],[8203,3996]],'#b46c51')
  line([[8209,4000],[8242,4012],[8237,4024],[8226,4019]],'#689596')
  line([[8250,4013],[8330,4039],[8292,4043],[8246,4030]],'#66969d')
  line(pool,'#a19e93')
  ctx.save()
  ctx.clip()
  // Tile joints, wash marks and the shadow of the twin entrance canopies.
  ctx.translate(7837,3950);ctx.rotate(.364)
  for(let i=0;i<380;i++){
    oval(rng()*178,rng()*116,rng()*8,i%2?'#78766625':'#ccc8b529',rng()*4)
  }
  for(let x=0;x<180;x+=2.5)line([[x,0],[x,120]],'#544f4822',.18)
  for(let z=0;z<120;z+=2.5)line([[0,z],[180,z]],'#544f4822',.18)
  ctx.restore()
  line([[7814,3999],[7821,4002]],'#1e28243c',9.4)
  line(pool,'#878782',1,true)
  line([[7814,4045],[7823,4052],[7834,4053],[7856,4065],[7861,4076],[7810,4061]],'#718246')
  line([[7917,4069],[7958,4071],[7964,4088],[7952,4103],[7923,4095]],'#6d7843')
  line(current,'#e8cf83')
  line(current,'#98643f',9,true)
  line(current,'#3b9db3',4.4,true)
  for(const basin of [adult,child]){
    const shore=contour(basin).map(({x,y}):Point=>[x,y])
    line(shore,'#258ab7');line(shore,'#ece7d9',2,true)
  }
  oval(7928,4026,10,'#e9e9da',7);oval(7928,4026,9,'#66b5bd',6)
  line([[7852,3977],[7848,3976],[7844,3979],[7844,3986],[7847,3993],[7850,3993],[7857,3989],[7863,3989],[7862,3987],[7859,3985]],'#91b7bc')
  for(const road of [promenade,stationPath])line(road,walk,4.7)
  for(const [x,z] of landings)line([[x-1,z+2.5],[x+5.6,z-14]],paving,3.6)
  for(const route of [bike,back,[[7865,3878],[7824,3940],[7779,4067]],[[7791,3925],[7740,4048]],[[7575,3864],[7559,3888],[7545,3922],[7542,3941]]] as Point[][]){
    line(route,stripe,3.75)
    line(route,route===bike?'#49413d':'#924633',3.18)
    if(route!==bike)ctx.setLineDash([4,4])
    line(route,'#e3ac44',.32)
    ctx.setLineDash([])
    along(route,50,(x,z,a)=>{
      ctx.save();ctx.translate(x,z);ctx.rotate(a)
      for(const s of [-1,1]){
        line([[s*.9,s*.8],[-s*.9,s*.8]],stripe,.21)
        line([[s*.3,s*.52],[s*.9,s*.8],[s*.3,s*1.08]],stripe,.24)
      }
      ctx.restore()
    })
  }
  for(const [x] of landings){
    ctx.save()
    const u=x+1.8
    ctx.translate(u,4072+(u-7789)*33/81)
    ctx.rotate(Math.atan2(33,81))
    for(let i=-2;i<=2;i++)line([[-1.69,i*.69],[1.69,i*.69]],stripe,.46)
    ctx.restore()
  }
  // Dappled contact shade is also visible outside the short shadow frustum.
  planting((x,z,h)=>{
    for(let i=0;i<4;i++)oval(x-h*.12,z+h*.12,h*(.66-.1*i),'#1a261526')
  })
  for(const group of parasols)along(group,4.1,(x,z)=>oval(x-1,z+1,1.92,'#1524344f'))
  for(const [x,z] of [[7933,3995],[7976,4008],[7986,4038],[7960,4058]])oval(x-2,z+2,9,'#19202230',6.5)
  // Mottled shadow beneath elevated road decks and the gallery.
  for(const path of [
    [[7800,3846],[7751,3980],[7741,3994],[7721,4003],[7705,3999],[7691,3984],[7691,3967],[7695,3952]],
    [[7840,3824],[7792,3965],[7754,4058]],
    loop.map(([x,z])=>[x,z]),eastern.slice(0,12).map(([x,z])=>[x,z])
  ] as Point[][]){
    for(let j=0;j<4;j++)line(path,'#1e1f2021',11+j*3)
  }
  ctx.save()
  ctx.globalCompositeOperation='source-atop'
  const noise=document.createElement('canvas')
  noise.width=noise.height=192
  const target=noise.getContext('2d')!
  const pixels=target.createImageData(192,192)
  for(let i=0;i<pixels.data.length;i+=4){
    const g=rng()<.5?0:255
    pixels.data[i]=pixels.data[i+1]=pixels.data[i+2]=g
    pixels.data[i+3]=rng()*31
  }
  target.putImageData(pixels,0,0)
  ctx.resetTransform()
  ctx.fillStyle=ctx.createPattern(noise,'repeat')!;ctx.fillRect(0,0,w,h)
  ctx.restore()
}

function planting(add:(x:number,z:number,h:number)=>void){
  const seed=random(1199236925)
  for(const path of [
    [[7200,3720],[7270,3768],[7360,3827],[7516,3916],[7544,3934]],
    [[7384,3732],[7491,3785],[7553,3796],[7625,3817]],
    [[7885,3943],[7931,3946],[8034,3952],[8156,3980]],
    [[7817,3995],[7825,3976],[7834,3958]],
    [[7909,3992],[7881,3982],[7859,3966]],
    [[7260,3732],[7476,3804],[7569,3844]],
    [[7346,3780],[7500,3820],[7570,3851]],
    [[7407,3848],[7484,3886],[7552,3919]],
    [[7500,3844],[7560,3864]],
    [[7604,3894],[7682,3868],[7745,3898]],
    [[7625,3980],[7691,4009],[7717,4015]],
    [[7621,3933],[7644,3907],[7663,3930],[7650,3965]],
    [[7810,4035],[7837,4058],[7854,4070]],
    [[7922,4078],[7952,4080],[7986,4097]],
    [[7988,4001],[8026,3962],[8045,3970]],
    [[8026,4027],[7993,4108]],
    [[8055,4039],[8044,4091],[8025,4135]],
    [[8183,4057],[8160,4130],[8208,4168]],
    [[8152,4011],[8205,4087],[8318,4125]],
    [[8303,4152],[8236,4157],[8188,4195]]
  ] as Point[][])along(path,7,(x,z)=>{
    const tx=x+seed()*5-2.5,tz=z+seed()*5-2.5
    add(tx,tz,5+seed()*6)
    if(seed()<.53)add(tx+seed()*6-3,tz-3-seed(),2+seed()*2)
  })
  for(const [x,z] of [[7830,4007],[7839,4012],[7894,3992],[7891,4004]])add(x,z,6.8)
  for(const [x,z,h] of [[7706,3945,6.1],[7727,3927,5.3],[7740,3931,4.8],[7725,3953,5.6]])add(x,z,h)
  for(const bed of galleryBeds)along(bed,1.42,(x,z)=>add(x,z,1.29+seed()*.59))
}

let sedan:T.BufferGeometry|undefined,suv:T.BufferGeometry|undefined
const contact=new T.PlaneGeometry(2.84,5.65).rotateX(-Math.PI/2)
function parked(b:Batch,ground:Height){
  if(!b.kit.has('Seoul road vehicles'))return
  const rng=random(552615436)
  // Use the painted bays on the gentler part of the eastern lot. Fit
  // the wheel plane to the actual park slope and skip terrain creases.
  along(parking,2.6,(u,w,a)=>{
    const cs=Math.cos(a),sn=Math.sin(a)
    const x=u+1.3*cs-2.5*sn,z=w+1.3*sn+2.5*cs
    if(x<7944||x>7983||rng()<.23)return
    const dy=(dx:number,dz:number)=>(ground(x+dx,z+dz)-ground(x-dx,z-dz))*.5
    const fore=v(-sn,dy(-sn,cs),cs),side=v(cs,dy(cs,sn),sn)
    if(Math.hypot(fore.y,side.y)>.113)return
    const up=fore.clone().cross(side).normalize(),y=ground(x,z)
    for(const s of [-1,1])for(const t of [-1.48,1.48]){
      const h=ground(x+s*cs-t*sn,z+s*sn+t*cs)
      if(Math.abs(y+side.y*s+fore.y*t-h)>.065)return
    }
    if(rng()<.5)fore.negate()
    fore.normalize();side.crossVectors(up,fore)
    const p=new T.Matrix4().makeBasis(side,up,fore).setPosition(x,y+.055,z)
    const shape=rng()<.3?(suv??=roadBody('suv',true)):(sedan??=roadBody('sedan',true))
    b.add(shape,'Seoul road vehicles',p,[0xd9dad8,0x3a4143,0xf1f1ec,0x324052,0xa3a5a9][Math.floor(rng()*5)])
    b.add(contact,'shadow',p,0xffffff)
  })
}

// Use the same 32 m grid and diagonal as SeoulLand, including road cuts.
// A new bridge batch may reuse this kit. Build the drape only once and
// release its geometry when the scene's material is discarded.
const surfaces=new WeakMap<Batch['kit'],T.BufferGeometry>()
function landscaping(b:Batch,ground:Height){
  const key='Ttukseom paths'
  let layer=surfaces.get(b.kit)
  if(!layer){
    const mesh=new T.PlaneGeometry(width,1024,width/32,32)
    mesh.rotateX(-Math.PI/2)
    const {position,uv}=mesh.attributes
    for(let i=0;i<position.count;i++){
      const x=west+width/2+position.getX(i),z=north+512+position.getZ(i)
      position.setXYZ(i,x,ground(x,z)+.034,z)
      uv.setXY(i,(x-west)/width,1-(z-north-shear*(x-west))/height)
    }
    mesh.computeVertexNormals()
    const map=b.kit.keep(canvasMap(3072,960,parkMap))
    // The drape carries map-scale features. A second, metre-scale
    // texture keeps the ground from blurring at pedestrian height.
    const rng=random(172203046)
    const grain=b.kit.keep(new T.DataTexture(Uint8Array.from({length:128*128},
      ()=>152+103*rng()**.5),128,128,T.RedFormat))
    grain.wrapS=grain.wrapT=T.RepeatWrapping
    grain.generateMipmaps=true
    grain.magFilter=T.LinearFilter;grain.minFilter=T.LinearMipmapLinearFilter
    grain.matrixAutoUpdate=false
    grain.matrix.set(width/11,0,0,shear*width/11,-height/11,0,0,0,1)
    grain.needsUpdate=true
    const material=new T.MeshStandardMaterial({map,alphaTest:.48,aoMap:grain,roughness:1})
    b.kit.set(key,material)
    material.addEventListener('dispose',()=>mesh.dispose())
    surfaces.set(b.kit,mesh)
    layer=mesh
  }
  b.add(layer,key,new T.Matrix4(),0xffffff)
  const seed=random(940877919)
  planting((x,z,h)=>{
    const y=ground(x,z)
    if(y>6.7)tree(b,x,y+.04,z,h,seed,h*(.85+.38*seed()),true)
  })
}

function contour(points:Point[],offset=0){
  const path=new T.CatmullRomCurve3(points.map(([x,z])=>new T.Vector3(x,0,z)),true)
  return path.getPoints(points.length*4).slice(0,-1).map((p,i)=>{
    const t=path.getTangent(i/(points.length*4))
    return new T.Vector2(p.x+t.z*offset,p.z-t.x*offset)
  })
}
function basins(){
  const lazy=new T.Shape(contour(current,2.5))
  lazy.holes.push(new T.Path(contour(current,-2.5)))
  const baby=new T.Shape()
  baby.absellipse(7928,4026,9.1,6.3,0,tau,false,-.12)
  const main=new T.Shape(contour(adult))
  const mesh=new T.ShapeGeometry([lazy,baby,main,new T.Shape(contour(child))])
  mesh.rotateX(Math.PI/2)
  const uv=mesh.attributes.uv
  for(let i=0;i<uv.count;i++)uv.setXY(i,uv.getX(i)*.27,uv.getY(i)*.27)
  return mesh
}
// The adult pool's southern end stands just above the sloping footpath.
// Close the space below the pool rather than suspending its end over turf.
function poolRim(){
  const shape=new T.Shape(contour(adult,-.7))
  shape.holes.push(new T.Path(contour(adult,.18)))
  return new T.ExtrudeGeometry(shape,{depth:1.1,bevelEnabled:false}).rotateX(Math.PI/2)
}

const v=(x:number,y:number,z:number)=>new T.Vector3(x,y,z)
const ring=new T.TorusGeometry(13.2,.22,6,56).rotateX(Math.PI/2)
const spray=new T.TorusGeometry(1.42,.086,5,16,Math.PI)
const shade=new T.ConeGeometry(1.9,.74,8)
// Four alternating fabric panels and their valances. A second instance
// rotated by one panel fills the gaps without a separate fabric material.
function parasolPanels(){
  const vertices:number[]=[]
  for(let i=0;i<4;i++){
    const a=i*tau/4,b=a+tau/8
    const x=1.9*Math.sin(a),z=1.9*Math.cos(a),u=1.9*Math.sin(b),w=1.9*Math.cos(b)
    vertices.push(0,.37,0, x,-.37,z, u,-.37,w,
      x,-.37,z, x,-.54,z, u,-.54,w,
      x,-.37,z, u,-.54,w, u,-.37,w)
  }
  const mesh=new T.BufferGeometry()
  mesh.setAttribute('position',new T.Float32BufferAttribute(vertices,3))
  mesh.computeVertexNormals()
  return mesh
}
const panels=parasolPanels()
const canopy=new T.CylinderGeometry(1,1,1,12,1,false,0,Math.PI).rotateZ(Math.PI/2)
const banner=new T.PlaneGeometry()
let water:T.BufferGeometry|undefined,rim:T.BufferGeometry|undefined
function swimmingPool(b:Batch,ground:Height){
  const key='Ttukseom pools'
  if(!b.kit.has(key)){
    const rng=random(807013767),data=new Uint8Array(128*128*4)
    for(let i=0;i<data.length;i+=4){
      const x=(i>>2)%128,z=(i>>9),a=tau*x/128,d=tau*z/128
      // Pinch two crossing wave fields into bright, seamless caustic lines.
      const p=Math.sin(a*5+1.4*Math.cos(d*3+a)),q=Math.sin(d*7+1.2*Math.cos(a*4-d))
      const light=Math.max(0,1-3*Math.abs(p+q))
      const g=187+rng()*10+10*(p+q)
      data.set([68+64*light,g+38*light,232+22*light,255],i)
    }
    const map=b.kit.keep(new T.DataTexture(data,128,128))
    map.wrapS=map.wrapT=T.RepeatWrapping;map.generateMipmaps=true
    map.magFilter=T.LinearFilter;map.minFilter=T.LinearMipmapLinearFilter;map.needsUpdate=true
    b.kit.set(key,new T.MeshStandardMaterial({map,bumpMap:map,bumpScale:.17,roughness:.24,metalness:.16,side:T.DoubleSide,
      emissive:0x083948,emissiveIntensity:.23}))
  }
  b.add(water??=basins(),key,new T.Matrix4().makeTranslation(0,10.104,0),0x40afc9)
  b.add(rim??=poolRim(),'base',new T.Matrix4().makeTranslation(0,10.14,0),0xc4c4b9)
  const metal=0xe6e5dc
  b.add(ring,'paint',new T.Matrix4().makeTranslation(7902,14.12,4039),metal)
  for(let i=0;i<8;i++){
    const x=7902+13.2*Math.cos(i*tau/8),z=4039+13.2*Math.sin(i*tau/8)
    b.rod('base',v(x,9.9,z),v(x,14.11,z),.094,metal)
  }
  for(let i=0;i<4;i++){
    b.add(spray,'paint',new T.Matrix4().makeTranslation(7848.1,10,3981+i*2.1),0x149fca)
  }
  // Lane rope at the rectangular end of the adult pool.
  for(const [x,z,u,w] of [[7868,4053,7877.2,4079.4],[7896.7,4053.8,7895.7,4077]]){
    b.rod('base',v(x,10.22,z),v(u,10.22,w),.28,0xa5a59c)
  }
  for(let i=0;i<36;i++){
    b.block('base',7870+i*.75,10.18,4058.1-i*.082,.73,.16,.16,i%2?0x114d78:metal,.11)
  }
  for(const [x,z,a] of [[7847,4008,-.39],[7867,3999,1.28],[7872,3984,1.36]]){
    b.block('base',x,10.62,z,9,.47,1.85,0x754932,a)
    for(const s of [-1,1]){
      b.block('base',x+Math.sin(a)*s,11.73,z+Math.cos(a)*s,9,.14,.12,0xc4b099,a)
      for(const t of [-4.2,0,4.2])b.block('base',x+t*Math.cos(a)+Math.sin(a)*s,11.16,z-t*Math.sin(a)+Math.cos(a)*s,.14,1.16,.14,0x82543e,a)
      b.block('base',x+s*4*Math.cos(a),10.12,z-s*4*Math.sin(a),.88,.93,1.85,0x67534a,a)
    }
  }
  for(const path of parasols)along(path,4.1,(x,z,a,i)=>{
    const y=ground(x,z)
    b.block('base',x,y+.95,z,.08,2.3,.08,metal)
    const roof=new T.Matrix4().makeRotationY(-a).setPosition(x,y+2.44,z)
    b.add(panels,'base',roof,[0x006db4,0x217cca,0x159eaa,0x1a68c2][i%4])
    b.add(panels,'base',roof.makeRotationY(tau/8-a).setPosition(x,y+2.44,z),0xfff6e1)
  })
  poolPavilions(b,ground)
  // Toilets beside the entrance and the park footpaths.
  for(const [x,z] of [[7826,3966],[7820,3983],[7810,4007],[8050,3984],[8051,4000]]){
    const y=ground(x,z),a=z<3968||x<7850?-.34:-.1
    b.block('base',x,y+1.47,z,4.32,3.74,7.6,0xd2cebc,a)
    b.block('base',x,y+3.34,z,4.95,.24,8.1,0x827e72,a)
    for(let i=-1;i<=1;i++)b.block('base',x+2.16*Math.cos(a)+2.3*i*Math.sin(a),y+2.43,z-2.16*Math.sin(a)+2.3*i*Math.cos(a),.1,.63,1.87,0x394745,a)
    b.block('base',x-2.16*Math.cos(a),y+1.28,z+2.16*Math.sin(a),.1,2.47,1.8,0x475852,a)
    b.block('base',x-2.3*Math.cos(a),y+2.72,z+2.3*Math.sin(a),.7,.14,2.64,0x687a7b,a)
  }
  for(const [x,z] of [[7951,4000],[7974,4031],[7980,4017]]){
    const y=ground(x,z)
    for(let i=0;i<4;i++)b.add(shade,'base',new T.Matrix4().makeRotationY(.43).scale(v(1.61,1.72,1.61)).setPosition(x+i*3,y+2.98,z+i),0xebece1)
    for(const i of [0,3,6,9])b.block('base',x+i,y+1.46,z+i*.34,.1,3,.1,metal)
  }
  for(const [x,z] of [[7851,3985],[7882,3991]]){
    b.rod('base',v(x,10,z),v(x,12.7,z),.26,0xfbc443)
    b.add(shade,'base',new T.Matrix4().makeTranslation(x,13,z),0xc14234)
  }
  // Joined white and pink tents along the eastern sun deck.
  for(let i=0;i<6;i++){
    const x=7944-i*1.17,z=4038+i*4.15
    for(const side of [-1,1]){
      const u=x+side*2.05,w=z+side*.58
      b.add(shade,'base',new T.Matrix4().makeRotationY(-.28).scale(v(1.35,1.52,1.35)).setPosition(u,13,w),i%3?0xe77989:metal)
      b.block('base',u,11.24,w,.08,2.51,.08,metal)
    }
  }
}

function poolPavilions(b:Batch,ground:Height){
  poolEntrance(b,ground)
  // Showers 1101935761/62 and the low poolside service buildings
  // 1101935765/66. The June aerial shows a red-and-white shop canopy.
  for(const [x,z,yaw,length,w,shop] of [
    [7933,3995,-.331,15,8,0],[7976,4008,-.331,15,8,0],
    [7986,4038,-.349,12,8,0],[7960,4058,1.246,15,9,1]
  ]){
    const h=ground(x,z),cs=Math.cos(yaw),sn=Math.sin(yaw)
    const block=(u:number,y:number,t:number,l:number,height:number,depth:number,color:number)=>{
      b.block('base',x+u*cs+t*sn,h+y,z-u*sn+t*cs,l,height,depth,color,yaw)
    }
    block(0,1.47,0,length,3.4,w,0xcdc7b5)
    for(const sign of [-1,1]){
      block(0,2.55,sign*w/2,length-.8,.62,.1,0x4d6869)
      block(0,.19,sign*w/2,length,.37,.13,0x767970)
      for(let u=-4;u<=4;u+=2)block(u,2.55,sign*w/2,.08,.68,.13,0xb9b8ab)
      block(sign*length/2,1.28,0,.1,2.43,2.17,0x46535c)
    }
    if(shop){
      block(0,3.2,0,length+.7,.27,w+.7,0x9b9b92)
      block(0,1.5,-w/2,length-.3,1.34,.15,0x273c40)
      for(let i=0;i<11;i++){
        const u=(i-5)*1.4,color=i%2?0xe8e3d9:0xcd312d
        block(u,2.62,-w/2-1.7,1.4,.21,3.6,color)
        block(u,2.43,-w/2-3.44,1.4,.32,.14,color)
      }
    }else{
      const mat=new T.Matrix4().makeRotationY(yaw).scale(v(length+.65,1.18,w*.5+.5))
      b.add(canopy,'base',mat.setPosition(x,h+3.16,z),0xe4e8e3)
    }
  }
  along([...pool,pool[0]],3.3,(x,z,a)=>{
    if(Math.hypot(x-7818,z-4000)<6.3)return
    const h=ground(x,z)
    b.block('base',x,h+.82,z,.09,1.85,.092,0x365453,-a)
    b.block('base',x,h+1.65,z,3.4,.06,.09,0x577774,-a)
  })
}

// Paired arched shelters and hanging banner, Seoul Media Hub 2008348.
// The site is shown in summer, without the dated opening schedule.
function poolEntrance(b:Batch,ground:Height){
  const key='Ttukseom pool entry'
  if(!b.kit.has(key)){
    const map=b.kit.keep(canvasMap(512,96,(ctx,w,h)=>{
      const sky=ctx.createLinearGradient(0,0,0,h)
      sky.addColorStop(0,'#d6eef7');sky.addColorStop(.52,'#ffffff');sky.addColorStop(1,'#92d2e9')
      ctx.fillStyle=sky;ctx.fillRect(0,0,w,h)
      for(let i=0;i<3;i++){
        ctx.fillStyle=['#75c4e4','#499fd6','#2678b9'][i]
        const y=76+i*8
        ctx.beginPath();ctx.moveTo(0,h);ctx.lineTo(0,y-24)
        ctx.bezierCurveTo(110,y+21,155,y-17,254,y)
        ctx.bezierCurveTo(344,y-12,431,y+17,w,y-39)
        ctx.lineTo(w,h);ctx.fill()
      }
      ctx.fillStyle='#104879';ctx.textAlign='center'
      ctx.font='900 35px sans-serif'
      ctx.fillText('한강공원 뚝섬수영장 개장',w*.5,54,436)
    }))
    const sign=new T.MeshStandardMaterial({map,roughness:.86})
    b.kit.set(key,sign)
    sign.side=T.FrontSide
  }
  const a=-.364,cs=Math.cos(a),sn=Math.sin(a),h=ground(7818,4000)
  const at=(u:number,y:number,t:number)=>v(7818+u*cs+t*sn,h+y,4000-u*sn+t*cs)
  const roof=new T.Matrix4().makeRotationY(a).scale(v(6.8,.68,2.29))
  for(const offset of [-2.29,2.29]){
    b.add(canopy,'base',roof.setPosition(at(0,3.3,offset)),0xf2efe4)
    const p=at(2.76,1.41,offset)
    b.block('base',p.x,p.y,p.z,1.64,3.17,4.5,0xd8d8cd,a)
    const q=at(1.92,1.89,offset)
    b.block('base',q.x,q.y,q.z,.09,1.37,3.45,0x375462,a)
    b.block('base',q.x,q.y-.73,q.z,.73,.11,3.82,0x868882,a)
    b.block('base',q.x,q.y,q.z,.16,1.43,.11,0xbcbebc,a)
  }
  for(const u of [-3.17,0,3.17])for(const t of [-4.52,0,4.52]){
    b.rod('base',at(u,-.15,t),at(u,3.34,t),.081,0xe1e2de)
  }
  b.rod('base',at(-3.26,3.31,-4.52),at(-3.26,3.31,4.52),.072,0xe1e2de)
  const mat=new T.Matrix4().makeRotationY(a-Math.PI/2).scale(v(6.97,1.31,1))
  const p=at(-3.31,2.65,0)
  b.block('base',p.x,p.y,p.z,.035,1.31,6.97,0xbfced1,a)
  b.add(banner,key,mat.setPosition(at(-3.35,2.65,0)),0xffffff)
}

// Close-up of the two-way cycle lane alongside Jabeolle. The repeated
// red bands, paired rails, steps and 20 roundels follow Seoul photo 03.
const lanes=new WeakMap<Batch['kit'],T.BufferGeometry>()
function galleryLane(b:Batch,ground:Height){
  const key='Jabeolle cycleway',span=Math.hypot(60,23),cs=60/span,sn=23/span
  const at=(t:number,q:number)=>{
    const x=7690+cs*t-sn*q,z=4029+sn*t+cs*q
    return v(x,ground(x,z)+.084,z)
  }
  let lane=lanes.get(b.kit)
  if(!lane){
    const mesh=new T.PlaneGeometry(1,1,4,72)
    const {position,uv}=mesh.attributes
    for(let i=0;i<position.count;i++){
      const p=at(uv.getY(i)*span,(uv.getX(i)-.5)*3.86)
      position.setXYZ(i,p.x,p.y,p.z)
    }
    mesh.computeVertexNormals()
    const map=b.kit.keep(canvasMap(180,3072,(ctx,w,h)=>{
      ctx.fillStyle='#423f39';ctx.fillRect(0,0,w,h)
      ctx.fillStyle='#764338'
      for(let y=560;y<1170;y+=38)ctx.fillRect(0,y,w,19)
      ctx.fillStyle='#f4eddd'
      for(const x of [6,w-13])ctx.fillRect(x,0,7,h)
      ctx.fillStyle='#e9b648';ctx.fillRect(w*.5-3,0,6,h)
      for(let i=0;i<2;i++){
        ctx.save()
        ctx.translate(i?47:w-47,i?2190:799);ctx.rotate(i*Math.PI);ctx.scale(1,1.5)
        ctx.beginPath();ctx.arc(0,0,33,0,tau)
        ctx.strokeStyle='#b3352c';ctx.lineWidth=8;ctx.stroke()
        ctx.fillStyle='#eeeae2';ctx.fill()
        ctx.fillStyle='#27282b';ctx.font='bold 36px sans-serif';ctx.textAlign='center'
        ctx.fillText('20',0,13);ctx.restore()
      }
      ctx.fillStyle='#e3af42';ctx.fillRect(0,1400,w,67)
      ctx.fillStyle='#f1eddd'
      for(let x=0;x<w;x+=46){
        ctx.beginPath();ctx.moveTo(x,1400);ctx.lineTo(x+21,1400)
        ctx.lineTo(x-10,1467);ctx.lineTo(x-31,1467);ctx.fill()
      }
    }))
    const mat=new T.MeshStandardMaterial({map,roughness:.93})
    mat.addEventListener('dispose',()=>mesh.dispose())
    b.kit.set(key,mat);lanes.set(b.kit,mesh);lane=mesh
  }
  b.add(lane,key,new T.Matrix4(),0xffffff)
  for(const q of [-2.04,2.04]){
    let last=at(3,q)
    for(let i=0;i<=22;i++){
      const p=at(3+i*2.45,q)
      b.rod('base',p.clone().setY(p.y-.2),p.clone().setY(p.y+1.11),.059,0x424e4d)
      if(i)for(const h of [.37,.68,1.05]){
        b.rod('base',last.clone().setY(last.y+h),p.clone().setY(p.y+h),.036,0x566363)
      }
      last=p
    }
  }
  for(let i=0;i<8;i++){
    const p=at(42,-2.8-i*.56)
    b.block('cement',p.x,7.97+i*.12,p.z,21.6,1.06,.58,0xb2ad9f,-Math.atan2(sn,cs))
  }
}

function bankside(b:Batch,ground:Height){
  galleryLane(b,ground)
  // Hangang Bus Ttukseom Seoul Bike dock, OSM node 13890054368.
  // Move its centre 2 m west to clear the pool fence, on a level slab.
  const dock=v(7800.2,ground(7801,4034.5)+.09,4038.6)
  b.block('base',dock.x,dock.y-.31,dock.z,2.21,.62,8.29,0x96978b,-.364)
  bikeRack(b,dock,-.364)
  for(const [x,z] of landings){
    b.block('base',x,7.075,z,3.51,.63,2.94,0xb1ac9f,-.38)
  }
  // Short joints keep the lowest promenade on its foundations. The outer
  // edge sits just inside the mapped bank, independent of the DEM triangles.
  for(let i=1;i<bank.length;i++){
    const [x,z]=bank[i-1],dx=bank[i][0]-x,dz=bank[i][1]-z
    const a=Math.atan2(dz,dx),length=Math.hypot(dx,dz),n=Math.ceil(length/12)
    for(let j=0;j<n;j++){
      const t=(j+.5)/n,u=x+dx*t+Math.sin(a)*2.3,w=z+dz*t-Math.cos(a)*2.3
      b.block('base',u,5.34,w,length/n+.13,2.02,4.57,0x878377,-a)
      b.block('base',u,6.39,w,length/n-.05,.12,4.55,0xb3b1a6,-a)
    }
  }
  const lit=b.kit.has('Street LEDs')
  along(bike,31,(u,w,a,i)=>{
    const shift=u>7722&&u<7734?-11.5:0 // beside the steps
    const x=u+Math.sin(a)*3.2+Math.cos(a)*shift,z=w-Math.cos(a)*3.2+Math.sin(a)*shift,y=ground(x,z)
    if(y<6.5||Math.abs(x-7760)<22)return
    b.block('base',x,y+2.57,z,.13,5.3,.13,0x484d4b)
    b.block('base',x,y+5.26,z,.43,.22,.74,0x404c55,-a)
    b.block(lit?'Street LEDs':'dim',x,y+5.13,z,.34,.07,.65,0xffdeb1,-a)
    if(lit){
      const normal=v(ground(x-1,z)-ground(x+1,z),2,ground(x,z-1)-ground(x,z+1)).normalize()
      lampPool(b,v(x,y+.14,z),new T.Quaternion().setFromUnitVectors(v(0,1,0),normal))
    }
    if(i%2===0||Math.abs(x-7835)<12)return
    const bx=u-Math.sin(a)*3.4,bz=w+Math.cos(a)*3.4,h=ground(bx,bz)
    b.block('base',bx,h+.46,bz,2.4,.13,.51,0x866345,-a)
    for(const s of [-.84,.84])b.block('base',bx+Math.cos(a)*s,h+.12,bz+Math.sin(a)*s,.16,.61,.42,0x565752,-a)
  })
  // OSM 174866928. The fixed star pattern is visible even between shows.
  for(let i=0;i<40;i++){
    const a=tau*i/40,r=6+6*Math.cos(a*5)**2
    const x=8109+r*Math.cos(a),z=4033+r*Math.sin(a)
    b.block(lit?'Street LEDs':'base',x,10.078,z,.45,.07,.45,i%2?0x87cdd6:0xdab589)
  }
}

export function ttukseom(b:Batch){
  const land=vergeLand.get(b.course)
  if(b.course.line.code!=='K7'||!land?.ground)return
  const ground=land.ground.bind(land)
  landscaping(b,ground)
  parked(b,ground)
  swimmingPool(b,ground)
  bankside(b,ground)
}

// The general cover raster marks a few of these basins as grass. Leave
// deliberate tree pits to planting() and keep automatic shrubs off paving.
export function ttukseomPaved(x:number,z:number){
  if(x<7728||x>8182||z<3860||z>4208)return false
  if(x>=8060&&x<=8162&&z>=3996&&z<=4184)return true
  if(x>=7818&&x<=7855&&z>=4071&&z<=4107)return true
  const east=x-7837+(z-3950)*.38,south=z-3950-(x-7837)*.38
  return east>=-63&&east<=195&&south>=-9&&south<=133
}

// Several one-way Cheongdam interchange links (OSM 202271438, 202271433,
// 218871491, 202271440, 202271435) were filtered out as trunk links.
// The west loop crosses its own return, the gallery and both carriageways.
// The deck anchors are estimated from the adjacent modelled roads; layers
// 3 and 2 need to stay vertically separate at the crossing near 7771,3954.
type RampPoint=[x:number,z:number,top:number]
const fork:RampPoint=[7768.85,3941.9,36.66]
const loop:RampPoint[]=[
  [7806.68,3909.62,44.10],[7802,3921,44.12],[7788,3940,44.2],[7780,3948,44.22],
  [7761,3959,44.19],[7751,3964,44.07],[7728,3971,43.6],[7703,3975,42.96],
  [7691,3974,42.57],[7681,3972,42.21],[7663,3964,41.47],[7647,3950,40.65],
  [7636,3932,39.84],[7631.24,3901.04,38.7],[7637,3882,38.05],[7656,3865,37.37],
  [7674,3859,36.98],[7693,3859,36.72],[7709,3864,36.61],[7726,3874,36.56],
  [7744,3890,36.56],[7759,3915,36.61],fork
]
const western:RampPoint[]=[
  [7493,3736,14.53],[7502,3743,14.81],[7520,3757,15.91],[7567,3777,19.52],
  [7605,3791,22.45],[7706,3826,30.14],[7728,3840,31.89],[7744,3857,33.36],
  [7756,3879,34.79],[7766,3912,36.23],[7768,3924,36.53],fork
]
const merge:RampPoint[]=[
  fork,[7771.38,3966.21,36.78],[7768,3985,36.77],[7758,4028,36.52],[7749,4059,36.3]
]
const eastern:RampPoint[]=[
  [7760,4067,36.25],[7779,4035,36.52],[7789,4006,36.67],[7803,3976,36.85],
  [7817,3954,36.87],[7836,3935,36.48],[7848,3927,36.02],[7861,3920,35.44],
  [7883,3913,34.37],[7908,3909,33.09],[7939,3911,31.42],[8022,3929,27.15],
  [8124,3951,22.92],[8201,3968,21.38],[8264,3982,22.35],[8317,3995,22.21]
]
// 202271437 → 1590343352 → 202271436. Tight return over Jayang
// station. The station renderer shares the exact deck rows for its piers.
const stationRamp:RampPoint[]=[
  [7790.3,3975.1,36.8],[7799.91,3957.17,37.24],[7808.19,3938.91,37.95],
  [7813.28,3916.59,38.7],[7818.24,3897.84,39.31],[7831.54,3860.86,39.9],
  [7844.88,3824.53,39.95],[7864.64,3770.85,39.95],[7870.59,3758.34,39.95],
  [7877.27,3749.09,39.95],[7877.59,3745.74,39.95],[7876.18,3742.68,39.95],
  [7873.44,3740.73,39.95],[7870.09,3740.41,39.95],[7867.03,3741.81,39.95],
  [7865.08,3744.56,39.95],[7862.26,3756.31,39.95],[7858.38,3768.52,39.95],
  [7846.75,3799.62,40.1],[7838.34,3822.1,40.73],[7827.19,3851.88,41.87],
  [7816.7,3881.27,43.22],[7809.66,3901.05,44.01],loop[0]
]
// Park entrance road 85960686 used to stop mid-field at 7896,3881.
// Reconnect its two omitted Gangbyeonbuk-ro links. OSM 85960666,
// 468603164 (under Jabeolle), 976911313 and 468603165 follow ground.
const arrivals:Point[]=[
  [7633,3789],[7701,3815.4],[7727.46,3821.3],[7774.14,3833.47],
  [7783.89,3838.26],[7793.65,3846.44],[7805.05,3850.42],[7827.6,3858.61],
  [7834.76,3861.14],[7852.42,3874.44],[7896,3881]
]
const departures:Point[]=[
  [7896,3881],[7923.52,3879.58],[7942.87,3883.61],[7971.34,3890.71],
  [7992.75,3896.73],[8037.64,3909.36],[8076.36,3920.11],[8114,3924]
]
const rampGrade=new WeakMap<number[],[number,number]>()
const supported=new WeakSet<number[]>()
// Approximate chainages in metres. Skip the tracks, the gallery's
// footprint, neighbouring ramps and the shared parts of the bridge.
const piers=[
  [52,89,126,164,201,238,275,312,349,387,424],
  [33,70,107,144,181,218,255,292,330],
  [33],
  [70,108,146,184,222,260,298,336,374,412,450,488,526,564],
  []
]
type Roads=Record<string,number[][]>
let rampSegments:number[][]|undefined
function ramps(){
  if(rampSegments)return rampSegments
  const rows:number[][]=[]
  for(const [n,path] of [loop,western,merge,eastern,stationRamp,arrivals,departures].entries()){
    const atGrade=path===arrivals||path===departures
    const knots=path.map(([x,z,y=0])=>v(x,y,z))
    const curve=new T.CatmullRomCurve3(knots)
    curve.arcLengthDivisions=1000
    const points=curve.getSpacedPoints(Math.ceil(curve.getLength()/(path===stationRamp?2.4:9.5)))
    const lift=(x:number)=>Math.round(-5*smoothstep(7724,7790,x)*(1-smoothstep(7852,7896,x)))
    // Remove sub-micron spline error at shared road graph nodes.
    points[0]=knots[0];points[points.length-1]=knots[knots.length-1]
    let chain=0
    const turn=(i:number)=>{
      if(!i||i===points.length-1)return 0
      const u=points[i].clone().sub(points[i-1]),t=points[i+1].clone().sub(points[i])
      return Math.round(Math.atan2(u.z*t.x-u.x*t.z,u.x*t.x+u.z*t.z)*100)
    }
    for(let i=1;i<points.length;i++){
      const p=points[i-1],q=points[i]
      const row=[p.x,p.z,q.x,q.z,6.3,atGrade?0:1,1,0,1,202271430+n,Math.round(chain*10),0,turn(i-1),turn(i)]
      if(atGrade)row.push(lift(p.x),lift(q.x))
      else rampGrade.set(row,[p.y,q.y])
      rows.push(row)
      const previous=chain
      chain+=Math.hypot(q.x-p.x,q.z-p.z)
      if(!atGrade&&piers[n].some(d=>d>=previous&&d<chain))supported.add(row)
    }
  }
  return rampSegments=rows
}
export function jayangRampRows(){
  return ramps().filter(row=>row[9]===202271434)
}
export function ttukseomRoads(roads:Roads){
  const mapped:Roads=Object.create(roads)
  for(const row of ramps()){
    const [x,z,u,w]=row,key=Math.floor((x+u)/500)+','+Math.floor((z+w)/500)
    if(!Object.hasOwn(mapped,key))mapped[key]=(roads[key]??[]).slice()
    mapped[key].push(row)
  }
  // The first 16 m of the local park road shares the entrance fork.
  // Trim its kerb without changing the source map used by other routes.
  const tile=mapped['31,15']
  const index=tile.findIndex(r=>r[9]===324&&r[10]===0)
  if(index>=0){
    const row=tile[index].slice()
    row[16]=164
    tile[index]=row
  }
  return mapped
}
export function ttukseomRoadLevel(c:Batch['course'],row:number[],x:number,z:number){
  if(c.line.code!=='K7'||x<7400||x>8350||z<3700||z>4090)return
  return rampGrade.get(row)?.[x===row[0]&&z===row[1]?0:1]
}

// Distances along the two outer barriers, in metres. These are the
// intersections of the offset edges with the joining road's footprint.
// Keep the barrier across grade-separated crossings of the same roads.
const openings:Record<number,[Point[],Point[]]>={
  2363:[[[5956,6016.4],[6054,6087.4]],[]],
  8170:[[[273.1,336.5]],[]],
  5607:[[[725.1,744.4],[894,929.2],[1333.5,1365.1],[1505,1567.6]],[]],
  202271430:[[],[[425.4,449]]],
  202271431:[[[0,7],[348.7,373]],[[0,24.2]]],
  202271432:[[[101.7,121]],[[42,121]]],
  202271433:[[[0,9.1],[626.4,651]],[[0,67.8],[567.9,651]]],
  202271434:[[[0,10.3]],[[0,43.1]]],
  202271435:[[[0,26.5],[281.2,283]],[[0,59.8]]],
  202271436:[[[0,16.4],[214.2,225]],[[184.4,225]]]
}
export function ttukseomBarrier(row:number[],sign:number,lo:number,hi:number,draw:(a:number,b:number)=>void){
  const gaps=openings[row[9]]?.[sign>0?0:1]
  if(gaps&&row[0]>=7440&&row[0]<=8350&&row[1]>=3700&&row[1]<=4100){
    const d=row[10]*.1
    for(const [a,b] of gaps){
      if(b-d<=lo||a-d>=hi)continue
      if(a-d>lo)draw(lo,a-d)
      lo=b-d
    }
  }
  if(lo<hi)draw(lo,hi)
}

const girder=new T.BoxGeometry()
// The two three-lane carriageways cross Jabeolle twice. A column at
// every road segment midpoint would pierce both the gallery and the
// station connection. Use selected bents and a shared head at 3900 m.
const approachBents=new Set([61160,61708,61997,785,1054,1399,2028,2439])
export function ttukseomRampPier(b:Batch,row:number[],land:{ground:Height},roadTop?:number){
  if(row[9]===202271434)return true
  const levels=rampGrade.get(row)
  const [x,z,u,w,,,,,,way,chain]=row
  if(!levels){
    if(roadTop===undefined||x<7710||x>7810||z<3790||z>3980||
      !(way===2363&&chain>=60462&&chain<=62316||way===8170&&chain>=632&&chain<=2595)||
      b.course.line.code!=='K7')return false
    if(approachBents.has(chain)){
      const a=(x+u)/2,d=(z+w)/2,base=land.ground(a,d)-.72,top=roadTop-3.06
      const yaw=Math.atan2(u-x,w-z),shift=chain===61160?6.38:0
      b.block('cement',a+shift*Math.cos(yaw),top+.75,d-shift*Math.sin(yaw),
        9.45+2*shift,1.67,2.23,0x989b96,yaw)
      b.block('column',a,(base+top)/2,d,3.1,top-base,2.58,0xadaeaa,yaw)
    }
    return true
  }
  const [from,to]=levels,yaw=Math.atan2(u-x,w-z)
  const span=Math.hypot(u-x,w-z),a=(x+u)/2,d=(z+w)/2,h=(from+to)/2
  const matrix=new T.Matrix4().makeRotationFromEuler(new T.Euler(Math.atan2(from-to,span),yaw,0,'YXZ'))
  b.add(girder,'base',matrix.scale(v(3.4,.97,Math.hypot(to-from,span)+.42)).setPosition(a,h-1.14,d),0x596966)
  if(!supported.has(row))return true
  const base=land.ground(a,d)-.68,top=h-2.31
  if(top<base)return true
  b.block('base',a,h-1.94,d,4.57,.81,1.98,0x989b96,yaw)
  b.block('column',a,(base+top)/2,d,1.81,top-base,1.71,0xadaeaa,yaw)
  // Tall luminaires on the outer rim of the elevated loop in the
  // official J-Bug entry photograph 05. Stop before the lower crossing.
  if(way===202271430&&chain<3900&&b.kit?.has('Street LEDs')){
    const at=(r:number,height:number)=>v(a+r*Math.cos(yaw),h+height,d-r*Math.sin(yaw))
    b.rod('base',at(-3,.42),at(-3,8.11),.076,0x606363)
    b.rod('base',at(-3,7.92),at(-1.39,8.24),.061,0x64686a)
    const head=at(-1.38,8.24)
    b.block('base',head.x,head.y,head.z,1.13,.21,.41,0x505859,yaw)
    b.block('Street LEDs',head.x,head.y-.124,head.z,.93,.07,.36,0xffe3ba,yaw)
    lampPool(b,at(0,.092),new T.Quaternion().setFromAxisAngle(v(0,1,0),yaw))
  }
  return true
}
