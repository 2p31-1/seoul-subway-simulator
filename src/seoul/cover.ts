// 4096 m tiles of 16 m cells from scripts/seoul/satellite.py.
export type Cover=Record<string,Uint8Array>
export function decodeCover(data:ArrayBuffer):Cover{
  const n=new DataView(data).getUint32(0,true)
  const names:string[]=JSON.parse(new TextDecoder().decode(new Uint8Array(data,4,n)))
  if(4+n+65536*names.length!==data.byteLength)throw new Error('Invalid Seoul land cover size')
  return Object.fromEntries(names.map((name,i)=>[name,new Uint8Array(data,4+n+i*65536,65536)]))
}

export function coverAt(tiles:Cover,x:number,z:number){
  const i=Math.floor(x/4096),j=Math.floor(z/4096)
  return tiles[i+','+j]?.[Math.floor((z-j*4096)/16)*256+Math.floor((x-i*4096)/16)]??0
}
