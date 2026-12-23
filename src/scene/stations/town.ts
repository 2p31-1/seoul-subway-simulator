import type {Batch} from '../geometry.ts'
import type {LightMode} from '../materials.ts'
import type {SeoulBlock} from '../seoul-facades.ts'
import {arexBlocks} from './arex-town.ts'
import {line34Blocks} from './line34-town.ts'
import {maglevBlocks} from './maglev-town.ts'
import {bands,grid,Pen,type P} from './town-parts.ts'

// Buildings with a model of their own, by the centre in the common data.
const blocks=new Map(Object.entries({...maglevBlocks,...arexBlocks,...line34Blocks}))
export const namedBlocks=[...blocks.keys()]
const inland=new Set(Object.keys(line34Blocks).map(k=>+k.split(',')[0]))
const lookup=(row:SeoulBlock)=>row[0]<-27000||inland.has(row[0])?blocks.get(row[0]+','+row[1]):undefined

/** Corrects the height that the far view and the roof queries use. */
export function namedRow(row:SeoulBlock):SeoulBlock{
  const block=lookup(row)
  if(!block)return row
  const copy=[...row] as SeoulBlock
  copy[5]=block.height
  return copy
}

/** Draws a named building and reports whether the common one is replaced. */
export function namedBuilding(b:Batch,row:SeoulBlock,ground:number,mode:LightMode){
  const block=lookup(row)
  if(!block)return false
  const d=new Pen(b,ground,mode),{form}=block,[x,z,,,,,,,,ring]=row
  const plan=d.turn(block.plan??(ring?Array.from({length:ring.length/2},(_,i)=>[x+ring[2*i],z+ring[2*i+1]] as P):[]))
  if(form&&plan.length){
    if(form.kind==='grid')grid(d,plan,form)
    else bands(d,plan,form)
  }
  block.draw?.(d,plan)
  return true
}
