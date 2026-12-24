import * as T from 'three'
import type {Surfaces} from './materials.ts'
import type {Shell} from './solids.ts'

/** Painted light and leaves. Nobody stands on them. */
export const airy=['reflection','shadow','Grove shade','Seoul contact','Seoul foliage','gate-arm','glint','Floor mirror']
const spheres=new WeakMap<T.BufferGeometry,Shell['sphere']>()
const orders=new WeakMap<T.BufferGeometry,ArrayLike<number>>()

/** The meshes of a finished batch. `shift` is how far its doors stand open:
 * nobody boards, so they count as closed. */
export function *shells(group:T.Object3D,kit:Surfaces,shift=0):Generator<Shell>{
  const skip=new Set<unknown>()
  for(const key of airy)if(kit.has(key)){skip.add(kit.material(key));skip.add(kit.material(key,true))}
  for(const mesh of group.children){
    if(!(mesh instanceof T.Mesh)||skip.has(mesh.material))continue
    const geometry=mesh.geometry as T.BufferGeometry,position=geometry.attributes.position
    let sphere=spheres.get(geometry)
    if(!sphere){
      if(!geometry.boundingSphere)geometry.computeBoundingSphere()
      const {center,radius}=geometry.boundingSphere!
      spheres.set(geometry,sphere=[center.x,center.y,center.z,radius])
    }
    let index:ArrayLike<number>|undefined=geometry.index?.array
    if(!index){
      index=orders.get(geometry)
      if(!index)orders.set(geometry,index=Uint32Array.from({length:position.count},(_,i)=>i))
    }
    let matrices:ArrayLike<number>|undefined,count=1
    if(mesh instanceof T.InstancedMesh){
      count=mesh.count
      matrices=mesh.instanceMatrix.array
      if(shift){
        const m=matrices=Float32Array.from(matrices)
        for(let o=0;o<m.length;o+=16){
          const k=shift/Math.sqrt(m[o+8]*m[o+8]+m[o+10]*m[o+10])
          m[o+12]+=k*m[o+8];m[o+14]+=k*m[o+10]
        }
      }
    }else if(!mesh.matrix.equals(identity))matrices=mesh.matrix.elements
    yield {position:position.array,index,matrices,count,sphere}
  }
}
const identity=new T.Matrix4()
