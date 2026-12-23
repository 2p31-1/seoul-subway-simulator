// 장면을 만드는 웹 함수를 여러 프레임에 나눠 부를 수 있게 바꾸는 변환. 실행은 pace.js가 한다.
// 소스에서 바꿀 자리를 정확히 한 번 찾지 못하면 빌드를 멈춘다.
const edits={
  'geometry.ts':[
    [`  finish(){
    for(const {shape,material,instances} of`,`  finish(){return drain(this.finishing())}
  *finishing(){
    for(const {shape,material,instances} of`],
    [`instances.forEach(([m,c],idx)=>{mesh.setMatrixAt(idx,m);mesh.setColorAt(idx,c)})`,
      `let idx=0
      for(const [m,c] of instances){mesh.setMatrixAt(idx,m);mesh.setColorAt(idx++,c);if(idx%2048===0)yield}`],
    [`      this.instances.push(mesh)
      this.group.add(mesh)
`,`      this.instances.push(mesh)
      this.group.add(mesh)
      yield
`],
    [`      this.ownGeometry.push(geom)
      this.group.add(mesh)
`,`      this.ownGeometry.push(geom)
      this.group.add(mesh)
      yield
`]
  ],
  'seoul-facades.ts':[
    [`  override finish(){
    if(this.p.length){`,`  override *finishing(){
    if(this.p.length){`],
    [`g.setIndex(this.idx);g.computeVertexNormals();g.computeBoundingSphere()
      const mesh=new T.Mesh(g,this.kit.material(this.material))`,`yield
      g.setIndex(this.idx)
      yield
      yield* normals(g)
      yield
      g.computeBoundingSphere()
      const mesh=new T.Mesh(g,this.kit.material(this.material))`],
    [`this.sheet=[];this.idx=[]
    }
    if(this.feet.length){`,`this.sheet=[];this.idx=[]
      yield
    }
    if(this.feet.length){`],
    [`    super.finish()
`,`    yield
    yield* super.finishing()
`]
  ],
  'ballast.ts':[
    ['  const layer=new T.LOD(),rock=new T.Object3D()\n','  later(b,function*(){\n  const layer=new T.LOD(),rock=new T.Object3D()\n'],
    ['  for(let i=start;i<end;i++){\n    const seed=random(Math.imul(i,3176891))','  for(let i=start;i<end;i++){\n    if((i-start)%6===5)yield\n    const seed=random(Math.imul(i,3176891))'],
    ['  chips.count=index\n}','  chips.count=index\n  }())\n}']
  ],
  'way.ts':[
    ['export function trackSection(','export function* trackSection('],
    ['    if(a<0)trackSpan(','    if(a<0)yield* trackSpan('],
    ['    if(z>c.length)trackSpan(','    if(z>c.length)yield* trackSpan('],
    ['  if(z>a)trackSpan(b,a,z)\n  b.finish()\n','  if(z>a)yield* trackSpan(b,a,z)\n  yield* rest(b)\n  yield* b.finishing()\n'],
    ['function trackSpan(','function* trackSpan('],
    ['    const start=split[j],end=split[j+1],mid=(start+end)/2\n','    yield\n    const start=split[j],end=split[j+1],mid=(start+end)/2\n']
  ],
  'seoul-roads.ts':[
    [`import * as T from 'three'
`,`import * as T from 'three'
import {prefs} from '../ui.ts'
`],
    [`    if(!roads)for(const row of rows)grade.original(row)
    for(const row of rows)this.segment(b,row,land,clearance,grade,stops?.get(row))
`,`    if(!roads)for(const row of rows)grade.original(row)
    this.steps=this.building(b,rows,land,clearance,scene,grade,stops,cell)
    if(!cell)drain(this.steps)
  }
  steps:Generator
  dry=false
  /** 차로와 신호만 먼저 만든다. 차는 차로가 생긴 때부터 움직이므로 웹과 같은 프레임에 있어야 한다. */
  static lay(course,kit,rows,land,clearance,roads){
    const tile=Object.create(RoadTile.prototype),nothing={course,kit,add(){},block(){},group:{get visible(){return prefs.roads}}}
    rows=corrected(rows)
    Object.assign(tile,{rows,traffic:[],dry:true,pavement:nothing,street:nothing})
    const grade=roadGrade(course,land,clearance,roads)
    for(const row of rows)tile.segment(nothing,row,land,clearance,grade)
    return tile.traffic
  }
  private *building(b,rows,land,clearance,scene,grade,stops,cell){
    for(const row of rows){this.segment(b,row,land,clearance,grade,stops?.get(row));yield}
`],
    ['    if(campusLinks.has(row)){\n','    if(campusLinks.has(row)){\n      if(this.dry)return\n'],
    ['      if(hi-lo<.03)return\n','      if(this.dry||hi-lo<.03)return\n'],
    ['    if(shoulder){\n','    if(shoulder&&!this.dry){\n'],
    ['    if(raised&&!teal&&!ttukseomRampPier(','    if(!this.dry&&raised&&!teal&&!ttukseomRampPier('],
    ['    if(overpass){\n','    if(overpass&&!this.dry){\n'],
    [`    const white=0xeae9df,yellow=0xe6ac27
`,`    if(this.dry){
      if((pedestrian||junction)&&firstLane<this.traffic.length&&roof===-Infinity&&control!=='uncontrolled'){
        const point=at(crossingAt,0,0)
        const signal={x:point.x,y:point.y,z:point.z,dx,dz,width,forward,back,divided,control,turns,grade:(b-a)/length,
          axis:Number(Math.abs(dx)<Math.abs(dz)),visible:this.street.group}
        for(let k=firstLane;k<this.traffic.length;k++){
          const lane=this.traffic[k]
          lane.crossing=signal
          lane.stop=lane.offset+(lane.sign>0?limit-1.96:crossingAt+4.02)
        }
      }
      return
    }
    const white=0xeae9df,yellow=0xe6ac27
`],
    ['    scene.add(this.pavement.finish().group,this.street.finish().group)\n',`    yield* this.pavement.finishing();yield* this.street.finishing()
    scene.add(this.pavement.group,this.street.group)
`]
  ],
  'seoul-land.ts':[
    ['  private mesh(i:number,j:number){','  private *mesh(i:number,j:number){'],
    ['    for(let n=0;n<pos.count;n++){\n      const x=(i+.5)*size+pos.getX(n)','    for(let n=0;n<pos.count;n++){\n      if(n%256===255)yield\n      const x=(i+.5)*size+pos.getX(n)'],
    [`    geometry.setAttribute('tunnelFrame',frame)
    geometry.computeVertexNormals()
`,`    geometry.setAttribute('tunnelFrame',frame)
    yield
    geometry.computeVertexNormals()
    yield
`],
    ['if(!this.skin.has(k))this.skin.set(k,this.mesh(i,j))','if(!this.skin.has(k))this.skin.set(k,yield* this.mesh(i,j))'],
    ['  skyline(b:Batch,x:number','  *skyline(b:Batch,x:number'],
    ['        this.forest(b,i,j,false)\n','        this.forest(b,i,j,false)\n        yield\n'],
    [`    const changed=token!==this.last
    if(changed){
      this.stream(x,z,active,u,v)
      this.last=token
    }
`,`    const laid=token!==this.last
    if(laid){this.last=token;this.lay(active,u,v)}
    const changed=paced(this,token,x,z,520,()=>this.stream(x,z,active,u,v))
`],
    ['    this.traffic?.update(x,z,time,active&&cars,this.lanes.values(),changed)\n  }\n',`    this.traffic?.update(x,z,time,active&&cars,this.lanes.values(),laid)
  }
  private lay(active:boolean,u:number,v:number){
    const keep=new Set<string>()
    if(active)for(let i=u-2;i<=u+2;i++)for(let j=v-2;j<=v+2;j++){
      const k=key(i,j)
      keep.add(k)
      if(!this.lanes.has(k))this.lanes.set(k,RoadTile.lay(this.c,this.kit,this.roads[k]??[],this,this.envelope,this.roads))
    }
    for(const k of this.lanes.keys())if(!keep.has(k))this.lanes.delete(k)
  }
`],
    ['this.decks.delete(k);this.lanes.delete(k)\n','this.decks.delete(k)\n'],
    ['  private stream(x:number','  private *stream(x:number'],
    [`    this.spans?.dispose();this.spans=undefined
    if(active){
      this.bridgeSpans(u,v)
`,`    // 다리 상판은 새 칸이 모두 선 뒤에 한꺼번에 바꾼다.
    const spans=this.spans;let next
    if(active){
      this.bridgeSpans(u,v)
      next=this.spans;this.spans=spans;next.group.removeFromParent()
      yield
`],
    ['[i,j])\n        koreanStalls(b,this,i,j)\n','[i,j])\n        yield* deck.steps\n        koreanStalls(b,this,i,j)\n        yield\n'],
    ['        this.grove(banks,i,j,seed)\n','        this.grove(banks,i,j,seed)\n        yield\n'],
    ['        oksuPark(banks,this,i,j)\n','        oksuPark(banks,this,i,j)\n        yield\n'],
    ['        this.bunds.set(k,banks.finish());this.scene.add(banks.group)\n','        yield* banks.finishing();yield* b.finishing()\n        this.bunds.set(k,banks);this.scene.add(banks.group)\n'],
    ['        this.lanes.set(k,deck.traffic)\n        this.streets.set(k,b.finish());this.scene.add(b.group)\n',
      `        this.streets.set(k,b);this.scene.add(b.group)
        const {terrain,roads,cars}=prefs
        banks.group.visible=terrain;deck.street.group.visible=roads;deck.pavement.group.visible=roads||cars
        yield
`],
    ['    for(const [k,m] of this.skin)if(!keep.has(k)){',`    spans?.dispose();this.spans=next
    if(next)this.scene.add(next.group)
    for(const [k,m] of this.skin)if(!keep.has(k)){`]
  ],
  'distant-city.ts':[
    [`    const id=cx+','+cz+low
    if(id===this.previous)return
    this.previous=id
`,`    if(cx+','+cz+low!==this.previous)drain(this.plan(cx,cz,low,detailed))()
  }
  /** 새 자리에서 보일 건물을 모두 놓아 본 뒤, 한꺼번에 바꾸는 함수를 준다. */
  *plan(cx:number,cz:number,low:boolean,detailed:(x:number,z:number,h:number,background:boolean)=>boolean){
    const id=cx+','+cz+low
`],
    ['      const tile=this.tiles.get(cell(i,j))\n      if(!tile)continue\n','      const tile=this.tiles.get(cell(i,j))\n      if(!tile)continue\n      yield\n'],
    [`    if(!this.blocks||towers.length>this.blocks.instanceMatrix.count){
`,`    const draft={matrices:new Float32Array(towers.length*16),colors:new Float32Array(towers.length*3),
      setMatrixAt(i,m){m.toArray(this.matrices,i*16)},setColorAt(i,c){c.toArray(this.colors,i*3)}}
    const commit=()=>{
    this.previous=id
    if(!this.blocks||towers.length>this.blocks.instanceMatrix.count){
`],
    [`    const mesh=this.blocks,matrix=new T.Matrix4(),color=new T.Color()
    mesh.count=towers.length
    for(const [i,row] of towers.entries()){
`,`    const live=this.blocks
    live.count=towers.length
    if(!live.instanceColor)live.setColorAt(0,new T.Color())
    live.instanceMatrix.array.set(draft.matrices);live.instanceColor.array.set(draft.colors)
    live.instanceMatrix.needsUpdate=true;live.instanceColor.needsUpdate=true
    }
    const mesh=draft,matrix=new T.Matrix4(),color=new T.Color()
    for(const [i,row] of towers.entries()){
      if(i%256===255)yield
`],
    [`    mesh.instanceMatrix.needsUpdate=true
    if(mesh.instanceColor)mesh.instanceColor.needsUpdate=true
`,`    return commit
`]
  ],
  'far-corridor.ts':[
    ['  bands([a,b]:Extent,low:boolean){','  *bands([a,b]:Extent,low:boolean){'],
    ['        if(d+60<=start||d>=end)continue\n','        if(d+60<=start||d>=end)continue\n        if(!this.cache.has(d))yield\n'],
    ['  bands(u:number,v:number,low:boolean){','  *bands(u:number,v:number,low:boolean){'],
    ["      const k=i+','+j\n      const layers=","      const k=i+','+j\n      yield\n      const layers="],
    [`      if(this.tile!==key){
        const tiles=this.streets.bands(i,j,low)
        this.street.upload(tiles.roads)
        this.yard.upload(tiles.yards)
        this.tile=key
      }
`,`      const self=this
      paced(this.streets,key,x,z,520,function*(){
        const tiles=yield* self.streets.bands(i,j,low)
        yield
        self.street.upload(tiles.roads)
        self.yard.upload(tiles.yards)
      })
`],
    [`      if(extent&&this.line!==line){
        this.track.upload(this.rail.bands(extent,low))
        this.line=line
      }
`,`      if(extent)paced(this.rail,line,x,z,520,function*(){
        const parts=yield* self.rail.bands(extent,low)
        yield
        self.track.upload(parts)
      })
`]
  ],
  'cityscape.ts':[
    ['  private distanceBlocks(cx','  private *distanceBlocks(cx'],
    [`    if(k===this.farKey)return
    this.farKey=k
    this.origin={x:cx,z:cz}
    this.horizon?.dispose()
    this.farRoads?.dispose();this.parked?.dispose()
    const b=this.horizon=`,`    if(k===this.farKey)return
    let extra=[]
    const b=`],
    ['const roads=this.farRoads=new Batch(','const roads=new Batch('],
    ['const parked=this.parked=new Batch(','const parked=new Batch('],
    ['      land.skyline(b,cx,cz,row=>{','      yield* land.skyline(b,cx,cz,row=>{'],
    ['        if(!rows)continue\n        for(const row of rows){\n          const [x,z,w,l,,height]=row','        if(!rows)continue\n        yield\n        for(const row of rows){\n          const [x,z,w,l,,height]=row'],
    ['b.ichon(this.land,this.envelope,roads,parked)\n      this.scene.add(roads.finish().group,parked.finish().group)',
      'b.ichon(this.land,this.envelope,roads,parked)\n      yield\n      yield* roads.finishing();yield* parked.finishing()\n      extra=[roads,parked]'],
    [`    this.scene.add(b.finish().group)
    this.horizon.group.traverse(o=>{o.castShadow=false;o.receiveShadow=false})
`,`    yield* b.finishing()
    b.group.traverse(o=>{o.castShadow=false;o.receiveShadow=false})
    return ()=>{
      this.farKey=k;this.origin={x:cx,z:cz}
      this.horizon?.dispose();this.farRoads?.dispose();this.parked?.dispose()
      this.horizon=b
      if(extra.length)[this.farRoads,this.parked]=extra
      this.scene.add(...extra.map(v=>v.group),b.group)
    }
`],
    ['    if(active)this.distanceBlocks(p.x,p.z,mode)\n','    paced(this,key(i,j)+mode+active,p.x,p.z,460,()=>this.move(p.x,p.z,i,j,mode,active))\n'],
    [`prefs.quality==='low',(u,v,h,bg)=>{
      if(bg)return Math.max(Math.abs(Math.floor(u/250)-Math.floor(x/250)),Math.abs(Math.floor(v/250)-Math.floor(z/250)))<=9
      const dx=Math.floor(u/tile)-i,dz=Math.floor(v/tile)-j
      const r=Math.max(Math.abs(dx),Math.abs(dz))
      return r<=12&&(h>=32||dx*dx+dz*dz<=144)||r<=20&&onHorizon(u,v,h)
    })
`,`prefs.quality==='low',this.detailed(x,z))
`],
    ['    if(this.horizon)this.horizon.group.visible=active\n','    if(this.horizon)this.horizon.group.visible=active&&Math.hypot(p.x-x,p.z-z)<700\n'],
    [`    const k=key(i,j)+mode+active
    if(k===this.last)return
    if(!this.last.includes(mode)){
      for(const b of this.built.values())b.dispose()
      this.built.clear()
    }
    this.last=k
    const need=`,`    if(this.floor)this.floor.visible=active
  }
  /** 먼 건물 묶음이 이미 그리는 자리인지. */
  private detailed(x:number,z:number){
    return (u,v,h,bg)=>{
      if(bg)return Math.max(Math.abs(Math.floor(u/250)-Math.floor(x/250)),Math.abs(Math.floor(v/250)-Math.floor(z/250)))<=9
      const dx=Math.floor(u/tile)-Math.floor(x/tile),dz=Math.floor(v/tile)-Math.floor(z/tile)
      const r=Math.max(Math.abs(dx),Math.abs(dz))
      return r<=12&&(h>=32||dx*dx+dz*dz<=144)||r<=20&&onHorizon(u,v,h)
    }
  }
  /** 새 자리의 먼 건물과 가까운 건물을 모두 만든 뒤 한꺼번에 바꾼다. */
  private *move(px:number,pz:number,i:number,j:number,mode:LightMode,active:boolean){
    const commit=active?yield* this.distanceBlocks(px,pz,mode):undefined
    const stale=!this.last.includes(mode),added:[string,Batch][]=[]
    const need=`],
    ['        if(this.built.has(id))continue\n','        if(!stale&&this.built.has(id))continue\n        yield\n'],
    ['        this.built.set(id,b.finish());this.scene.add(b.group)\n','        yield* b.finishing();added.push([id,b])\n'],
    [`    if(this.floor)this.floor.visible=active
    for(const [key,b] of this.built)if(!need.has(key)){b.dispose();this.built.delete(key)}
`,`    // commit을 부르면 distantCity가 새 자리의 건물을 바로 찾으므로 미리 준비한다.
    const towers=commit&&prefs.weather==='clear'&&this.distantCity?yield* this.distantCity.plan(px,pz,prefs.quality==='low',this.detailed(px,pz)):undefined
    for(const [key,b] of this.built)if(stale||!need.has(key)){b.dispose();this.built.delete(key)}
    for(const [id,b] of added){this.built.set(id,b);this.scene.add(b.group)}
    commit?.();towers?.()
    this.last=key(i,j)+mode+active
`]
  ],
  'world.ts':[
    ['  private advance(){\n','  private advance(){\n    beginFrame()\n'],
    [`      for(let i=key-back;i<=key+front;i++){
        if(!this.track.has(i)){
          const b=trackSection(c,this.kit,i*len,(i+1)*len)
          this.track.set(i,b);this.scene.add(b.group)
        }
      }
`,`      this.reach=[back,front]
`],
    ['    let budget=true\n    for(const s of this.stations.values()){',`    track(this,i=>trackSection(c,this.kit,i*len,(i+1)*len),key,...this.reach,(i,b)=>{this.track.set(i,b);this.scene.add(b.group)})
    let budget=true
    for(const s of this.stations.values()){`]
  ]
}
/** 이 파일을 바꿔야 하면 바꾼 소스를, 아니면 undefined를 준다. */
export function paceSource(id,code){
  const name=/\/src\/scene\/([^/]+)$/.exec(id)?.[1],list=edits[name]
  if(!list)return
  for(const [from,to] of list){
    if(code.split(from).length!==2)throw Error(name+'에서 바꿀 자리를 한 번 찾지 못함: '+from.split('\n').find(l=>l.trim()))
    code=code.replace(from,()=>to)
  }
  return `import {beginFrame,drain,later,normals,paced,rest,track} from ${JSON.stringify(new URL('pace.js',import.meta.url).pathname)}\n`+code
}
