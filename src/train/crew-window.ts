import type {TrainSpec} from './fleet.ts'
import {hasPhotoModel} from './photo/index.ts'
import {Vector3} from 'three'

export function koreanEye(f:TrainSpec){
  if(/^K[jkn]$/.test(f.code))return new Vector3(0,f.floor+1.394,-f.length/2+1.31)
  if(f.code==='Ke')return new Vector3(-.316,f.floor+1.373,-f.length/2+1.735)
  const x=f.code==='Kl'?0:f.code==='K7'?.08:f.width*.129*(f.code==='K9'?1:-1)
  return new Vector3(x,f.floor+1.39,-f.length/2+1.819)
}

// In coach coordinates, +z runs towards the rear. Keep the station target
// tied to the modelled cutout, including the first passenger door pocket.
export function crewLimits(f:TrainSpec){
  const nose=-f.length/2
  return {front:nose+.48,cabBack:Math.min(f.doors[0]-f.doorWidth/2-.135,nose+(f.code==='K4'?1.91:2.21))}
}

export function crewWindow(f:TrainSpec,{front,cabBack}=crewLimits(f)){
  const korail=f.code==='K1',express=f.code==='KeX'
  const size=korail?.646:Math.min(.704,(cabBack-front)*.55),dc=korail?front+.84:cabBack-size/2-.09
  const glazing=express?.39:size-.187
  const left=dc-glazing/2,right=hasPhotoModel(f.code)?Math.min(dc+glazing/2,f.doors[0]-f.doorWidth+.08):dc+glazing/2
  const fixedWidth=express||korail?0:Math.max(.07,dc-size/2-front-.08)
  const single=/^K[blmp]$/.test(f.code)
  // Prefer the wider fixed window on cars with a narrow crew door. The
  // Line 5 quarter light has a separate external surround (woojin.ts).
  const fixed=fixedWidth>right-left
  const z=single?(front+cabBack)/2:f.code==='K5'?front+.29:fixed?(front+dc-size/2)/2:(left+right)/2
  const y=f.floor+(single?1.277:fixed?1.302:1.238)
  return {size,dc,left,right,fixedWidth,single,z,y}
}
