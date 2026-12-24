import * as T from 'three'
import {HALF,type Batch,type Lamp} from './geometry.ts'
import type {Surfaces} from './materials.ts'

// Ceiling lights mirrored in polished stone. A lamp shows in the floor where
// the line from the eye to its mirror image, as far below the floor as the lamp
// hangs above it, crosses the floor. The vertex shader moves one plate per lamp
// to that place, so nothing is drawn twice and no picture is needed.
//
// One instance carries: its matrix, the lamp's outline laid on the floor below
// it (the unused length of the normal holds the free lengths ahead and back,
// ten times the one plus a hundredth of the other); its
// colour, ten times the strength plus the height of the lamp, and the width of
// the floor on both sides of the lamp.
export const floorMirror='Floor mirror'
/** Half-angle of the blur: polished granite, a little wavy. Duller floors
 * blur up to twice as much. */
const blur=.0065
export const mirrorMath={blur,radiance:2.6}

/** Strength 3 suits stone with crisp images, 1 a floor with a dull sheen.
 * `lo` and `hi` bound the floor across the track, `back` and `ahead` along it. */
export function mirrorLamp(b:Batch,d:number,x:number,f:number,w:number,l:number,height:number,lo:number,hi:number,strength:1|2|3=3,back=60,ahead=60){
  const side=b.course.layoutSign(d),low=x-Math.min(lo,hi),high=Math.max(lo,hi)-x
  if(low<0||high<0||height<=0||height>=10)return
  mirrorMaterial(b.kit)
  // `Color` only carries three numbers here.
  const packed=new T.Color().setRGB(strength*10+height,side>0?low:high,side>0?high:low,T.LinearSRGBColorSpace)
  b.place(plate,floorMirror,d,x,f+.021,w,l,mirrorReach(back,ahead),packed,0,-HALF)
}
export const mirrorReach=(back:number,ahead:number)=>Math.max(1,Math.round(Math.min(ahead,60)*10))+Math.max(.0001,Math.min(back,60))/100
/** Lamps that make one image: a lamp inside its ring, tubes side by side, and
 * tubes one behind the other. */
export function mirrorFittings(lamps:readonly Lamp[]){
  const cells=new Map<string,Lamp[]>(),fittings:Lamp[]=[],cell=(v:number)=>Math.floor(v/2)
  for(const p of lamps){
    let near:Lamp|undefined
    for(let i=-1;i<=1&&!near;i++)for(let j=-1;j<=1&&!near;j++)near=cells.get(cell(p.d)+i+'/'+(cell(p.x)+j))?.find(q=>{
      if(Math.abs(q.y-p.y)>=.2)return false
      const dx=Math.abs(q.x-p.x),dd=Math.abs(q.d-p.d),inside=dx<=Math.abs(q.w-p.w)/2+.01&&dd<=Math.abs(q.l-p.l)/2+.01&&(q.w-p.w)*(q.l-p.l)>=0
      return inside||dd<.05&&Math.abs(q.l-p.l)<.1&&dx-(q.w+p.w)/2<.2||dx<.05&&Math.abs(q.w-p.w)<.1&&dd-(q.l+p.l)/2<.2&&q.l+p.l<1
    })
    if(near){
      const l=Math.min(near.x-near.w/2,p.x-p.w/2),r=Math.max(near.x+near.w/2,p.x+p.w/2),a=Math.min(near.d-near.l/2,p.d-p.l/2),z=Math.max(near.d+near.l/2,p.d+p.l/2)
      near.x=(l+r)/2;near.w=r-l;near.d=(a+z)/2;near.l=z-a;near.y=Math.min(near.y,p.y)
    }else{
      const q={...p},key=cell(p.d)+'/'+cell(p.x)
      fittings.push(q);cells.set(key,[...cells.get(key)??[],q])
    }
  }
  return fittings
}
/** Mirrors the lights a batch has placed over the given stretches of floor.
 * An unbroken row is cut into pieces short enough for a curve. No image hangs
 * in the holes, nor beyond the end walls of a hall. */
export function mirrorLamps(b:Batch,lamps:readonly Lamp[],floors:readonly {left:number,right:number,a?:number,z?:number}[],f:number,strength:1|2|3,holes:readonly {from:number,to:number,left:number,right:number}[]=[]){
  for(const {d,x,y,w,l} of mirrorFittings(lamps.filter(p=>p.y-f>=2.1&&p.y-f<=9.5&&Math.min(p.w,p.l)>=.03))){
    const p=floors.find(p=>x>p.left&&x<p.right)
    if(!p)continue
    // The blur of neighbouring pieces adds up to that of the whole.
    const n=Math.ceil(l/9)
    for(let i=0;i<n;i++){
      const at=d+((i+.5)/n-.5)*l
      let back=at-(p.a??-Infinity),ahead=(p.z??Infinity)-at
      for(const h of holes)if(x>h.left-.6&&x<h.right+.6){
        if(at<h.from)ahead=Math.min(ahead,h.from-at)
        else if(at>h.to)back=Math.min(back,at-h.to)
        else back=0
      }
      if(Math.min(back,ahead)>.05)mirrorLamp(b,at,x,f,w,l/n,y-f,p.left,p.right,strength,back,ahead)
    }
  }
}
const plate=new T.PlaneGeometry()

const pars=/* glsl */`
varying vec3 vMirrorAt;
varying vec3 vMirrorCentre;
varying vec4 vMirrorAxes;
varying vec4 vMirrorSize;
varying vec4 vMirrorLimit;
`
function material(){
  const m=new T.MeshBasicMaterial({transparent:true,depthWrite:false,blending:T.AdditiveBlending,fog:false,side:T.DoubleSide})
  m.customProgramCacheKey=()=>'floor-mirror-v2'
  m.onBeforeCompile=s=>{
    s.vertexShader=s.vertexShader
      .replace('#include <common>','#include <common>'+pars)
      .replace('#include <project_vertex>',`
        mat4 lampModel=modelMatrix*instanceMatrix;
        vec3 across=lampModel[0].xyz,along=lampModel[1].xyz,centre=lampModel[3].xyz;
        float lampWide=length(across),lampLong=length(along);
        across/=lampWide;along/=lampLong;
        float strength=floor(instanceColor.r*.1),lampHigh=instanceColor.r-strength*10.;
        float eye=max(cameraPosition.y-centre.y,.001),fold=eye/(eye+lampHigh);
        vec2 off=centre.xz-cameraPosition.xz;
        // Blur of the image in the plane of the lamp, wider along the view.
        float reach=length(off)+lampLong*.5,range2=reach*reach+(eye+lampHigh)*(eye+lampHigh);
        float spread=min(${blur}*(2.5-.5*strength)*range2/(eye+lampHigh)*2.4,4.);
        vec3 corner=centre+across*(position.x*lampWide+sign(position.x)*spread)+along*(position.y*lampLong+sign(position.y)*spread);
        corner.xz=cameraPosition.xz+(corner.xz-cameraPosition.xz)*fold;
        vMirrorAt=corner;vMirrorCentre=centre;
        vMirrorAxes=vec4(across.xz,along.xz);
        vMirrorSize=vec4(lampWide*.5,lampLong*.5,lampHigh,strength);
        vMirrorLimit=vec4(instanceColor.g,instanceColor.b,floor(length(lampModel[2].xyz))*.1,fract(length(lampModel[2].xyz))*100.);
        vec4 mvPosition=viewMatrix*vec4(corner,1.);
        gl_Position=projectionMatrix*mvPosition;
      `)
    s.fragmentShader=s.fragmentShader
      .replace('#include <common>','#include <common>'+pars)
      .replace('#include <color_fragment>',`
        {
          vec2 ray=vMirrorAt.xz-cameraPosition.xz,spot=vMirrorAt.xz-vMirrorCentre.xz;
          float side=dot(spot,vMirrorAxes.xy),run=dot(spot,vMirrorAxes.zw);
          // Only where there is a floor to show it.
          if(cameraPosition.y<=vMirrorCentre.y||side<-vMirrorLimit.x||side>vMirrorLimit.y||run>vMirrorLimit.z||run<-vMirrorLimit.w)discard;
          float eye=cameraPosition.y-vMirrorAt.y,fold=(eye+vMirrorSize.z)/eye;
          vec2 at=cameraPosition.xz+ray*fold-vMirrorCentre.xz;
          vec2 local=vec2(dot(at,vMirrorAxes.xy),dot(at,vMirrorAxes.zw));
          float flatway=length(ray),range=length(vec2(flatway,eye))*fold;
          float slant=eye/length(vec2(flatway,eye)),wide=${blur}*(2.5-.5*vMirrorSize.w)*range+.004,deep=wide/slant;
          vec2 view=flatway>.001?ray/flatway:vec2(1.,0.);
          vec2 facing=abs(vec2(dot(view,vMirrorAxes.xy),dot(view,vMirrorAxes.zw)));
          vec2 soft=sqrt(facing*facing*deep*deep+(1.-facing*facing)*wide*wide);
          vec2 lit=.5*(tanh(clamp((local+vMirrorSize.xy)/soft,-9.,9.))-tanh(clamp((local-vMirrorSize.xy)/soft,-9.,9.)));
          float fresnel=.04+.96*pow(1.-slant,5.);
          diffuseColor=vec4(vec3(.97,.99,1.)*min(fresnel*vMirrorSize.w*${mirrorMath.radiance},1.4)*lit.x*lit.y,1.);
        }
      `)
  }
  return m
}
export function mirrorMaterial(kit:Surfaces){
  if(!kit.has(floorMirror))kit.set(floorMirror,material())
}
