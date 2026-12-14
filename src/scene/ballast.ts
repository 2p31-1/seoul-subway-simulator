import * as T from 'three'
import {random} from './geometry.ts'
import type {Surfaces} from './materials.ts'

// Seamless crushed stone. The nearest two jittered cell centres describe
// an angular grain and its joints. All lengths below are in texture pixels.
export function ballast(kit:Surfaces){
  const key='ballast'
  if(kit.has(key))return key
  const size=512,grid=32,pitch=size/grid,seed=random(7361)
  const cells=Array.from({length:grid*grid},()=>({
    x:seed(),y:seed(),tone:77+seed()*89+seed()*51,rust:seed()**4,angle:seed()*6.28
  }))
  const pixels=new Uint8Array(size*size*4),normals=new Uint8Array(size*size*4)
  for(let y=0;y<size;y++)for(let x=0;x<size;x++){
    const a=x/pitch,b=y/pitch,i=(y*size+x)*4
    let closest=Infinity,next=Infinity,c=cells[0],dx=0,dy=0
    for(let r=Math.floor(b)-1;r<=b+1;r++)for(let q=Math.floor(a)-1;q<=a+1;q++){
      const point=cells[((r+grid)%grid)*grid+(q+grid)%grid]
      const u=a-q-point.x,v=b-r-point.y,rr=u*u+v*v
      if(rr<closest){next=closest;closest=rr;c=point;dx=u;dy=v}
      else if(rr<next)next=rr
    }
    const edge=Math.min(1,(next-closest)*5)
    const facet=Math.floor((Math.atan2(dy,dx)+c.angle)*.83)/.83-c.angle
    const nx=Math.cos(facet),ny=Math.sin(facet)
    const shade=(c.tone+(seed()-.5)*53)*(1+.17*ny-.1*nx)*(.39+.61*edge)
    pixels[i]=Math.min(255,shade*(1+c.rust*.19))
    pixels[i+1]=Math.min(255,shade*(.98-c.rust*.13))
    pixels[i+2]=Math.min(255,shade*(.94-c.rust*.3))
    normals[i]=128+nx*68;normals[i+1]=128+ny*68;normals[i+2]=228
    normals[i+3]=pixels[i+3]=255
  }
  function texture(bytes:Uint8Array){
    const t=kit.keep(new T.DataTexture(bytes,size,size))
    t.wrapS=t.wrapT=T.RepeatWrapping
    t.minFilter=T.LinearMipMapLinearFilter;t.magFilter=T.LinearFilter
    t.generateMipmaps=true;t.anisotropy=8;t.needsUpdate=true
    return t
  }
  const map=texture(pixels)
  map.colorSpace=T.SRGBColorSpace
  return kit.set(key,new T.MeshStandardMaterial({map,normalMap:texture(normals),roughness:.94}))
}
