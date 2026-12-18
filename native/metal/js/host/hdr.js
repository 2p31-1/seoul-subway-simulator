// HDRLoader 대역. 화소는 렌더러가 원본 파일에서 직접 푼다.
import * as T from 'three'
import {clean} from './dom.js'
export class HDRLoader{
  async loadAsync(url){
    const path=clean(url),[width,height]=globalThis.native?.size?.(path)??[2048,1024]
    const map=new T.DataTexture(null,width,height,T.RGBAFormat,T.HalfFloatType)
    map.source.data={path,width,height}
    map.colorSpace=T.LinearSRGBColorSpace
    map.minFilter=map.magFilter=T.LinearFilter
    map.generateMipmaps=false;map.flipY=true;map.needsUpdate=true
    return map
  }
}
