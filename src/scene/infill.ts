import {unzip} from '../city.ts'
import type {SeoulBlock} from './seoul-facades.ts'

async function read(file:string):Promise<SeoulBlock[]>{
  return JSON.parse(new TextDecoder().decode(await unzip(file)))
}

// Both inputs have the same footprint schema. Keep one tile index so that
// buildings follow the same track clearance, ground contact and LOD rules.
export async function loadSeoulBuildings(file:string){
  const [blocks,extra]=await Promise.all([read(file),read('./data/seoul-infill.bin')])
  for(const block of extra)blocks.push(block)
  return blocks
}
