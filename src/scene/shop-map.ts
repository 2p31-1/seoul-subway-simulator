import {unzip} from '../city.ts'

export type ShopKind='cafe'|'bakery'|'restaurant'|'fastfood'|'bar'|'market'|'pharmacy'|'clinic'|'bank'|'beauty'|'fashion'|'estate'|'laundry'|'retail'|'service'
// Building anchor + storefrontSite edge convention. Floor 0 means unreported,
// not a basement. Edge, lateral offset and density are inferred, not surveyed.
export type ShopSite=[x:number,z:number,edge:number,offset:number,floor:number,name:string,kind:ShopKind,density:number]
const byBlock=new Map<number,ShopSite[]>()
const empty:readonly ShopSite[]=[]
let loading:Promise<void>|undefined

async function read(){
  const data:ShopSite[]=JSON.parse(new TextDecoder().decode(await unzip('./data/seoul-shops.bin')))
  for(const row of data){
    const id=row[0]*262144+row[1]
    const group=byBlock.get(id)
    if(group)group.push(row)
    else byBlock.set(id,[row])
  }
}
export function loadShopMap(){
  return loading??=read().catch(error=>{loading=undefined;throw error})
}
export function shopsAt(x:number,z:number):readonly ShopSite[]{
  return byBlock.get(x*262144+z)??empty
}
