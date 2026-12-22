/** Triangles of the scenery around one place, to stand on and to bump into.
 * They are the ones on screen, so a stair or a doorway needs no second model. */

/** One mesh: float positions, an index, and a 4 x 4 matrix for every copy. */
export interface Shell {
  position:ArrayLike<number>
  index:ArrayLike<number>
  /** Column-major, one after another. None: the mesh is in world metres. */
  matrices?:ArrayLike<number>
  count:number
  /** Around the positions of the mesh: x, y, z and radius. */
  sphere:readonly [number,number,number,number]
}

/** Half the side of the square looked after, and how far the eye may move
 * before it is gathered anew. */
// Local names: a page looks Math up by name on every call before it is warm.
const {abs,floor,max,min,sqrt}=Math
const reach=6,slack=3,cells=2*reach
export const below=9,above=14

export class Solids {
  /** Nine numbers for each triangle. */
  private corners:number[]=[]
  /** Triangles of each cell: those that bear or cover, and all of them. */
  private level:number[][]=Array.from({length:cells*cells},()=>[])
  private grid:number[][]=Array.from({length:cells*cells},()=>[])
  private x=Infinity
  private y=0
  private z=0
  private stamp=-1
  get triangles(){return this.corners.length/9}
  /** `stamp` changes whenever `shells` would return something else. */
  gather(x:number,y:number,z:number,stamp:number,shells:()=>Iterable<Shell>){
    if(stamp===this.stamp&&abs(x-this.x)<slack&&abs(y-this.y)<slack&&abs(z-this.z)<slack)return
    this.x=x;this.y=y;this.z=z;this.stamp=stamp
    this.corners.length=0
    for(const cell of this.grid)cell.length=0
    for(const cell of this.level)cell.length=0
    for(const shell of shells())this.add(shell)
  }
  private near(x:number,y:number,z:number,r:number){
    return abs(x-this.x)<reach+r&&abs(z-this.z)<reach+r&&y+r>this.y-below&&y-r<this.y+above
  }
  private add({position:p,index,matrices:m,count,sphere:[cx,cy,cz,radius]}:Shell){
    if(!m){
      if(!this.near(cx,cy,cz,radius))return
      for(let i=0;i<index.length;i+=3){
        const a=index[i]*3,b=index[i+1]*3,c=index[i+2]*3
        this.triangle(p[a],p[a+1],p[a+2],p[b],p[b+1],p[b+2],p[c],p[c+1],p[c+2])
      }
      return
    }
    for(let n=0,o=0;n<count;n++,o+=16){
      const a=m[o],b=m[o+1],c=m[o+2],d=m[o+4],e=m[o+5],f=m[o+6],g=m[o+8],h=m[o+9],i=m[o+10]
      const u=m[o+12],v=m[o+13],w=m[o+14]
      const scale=sqrt(max(a*a+b*b+c*c,d*d+e*e+f*f,g*g+h*h+i*i))
      if(!this.near(a*cx+d*cy+g*cz+u,b*cx+e*cy+h*cz+v,c*cx+f*cy+i*cz+w,radius*scale))continue
      for(let k=0;k<index.length;k+=3){
        const q=index[k]*3,r=index[k+1]*3,s=index[k+2]*3
        const qx=p[q],qy=p[q+1],qz=p[q+2],rx=p[r],ry=p[r+1],rz=p[r+2],sx=p[s],sy=p[s+1],sz=p[s+2]
        this.triangle(a*qx+d*qy+g*qz+u,b*qx+e*qy+h*qz+v,c*qx+f*qy+i*qz+w,
          a*rx+d*ry+g*rz+u,b*rx+e*ry+h*rz+v,c*rx+f*ry+i*rz+w,
          a*sx+d*sy+g*sz+u,b*sx+e*sy+h*sz+v,c*sx+f*sy+i*sz+w)
      }
    }
  }
  private triangle(a:number,b:number,c:number,d:number,e:number,f:number,g:number,h:number,i:number){
    if(max(b,e,h)<this.y-below||min(b,e,h)>this.y+above)return
    const left=this.x-reach,near=this.z-reach
    const x0=max(0,floor(min(a,d,g)-left)),x1=min(cells-1,floor(max(a,d,g)-left))
    const z0=max(0,floor(min(c,f,i)-near)),z1=min(cells-1,floor(max(c,f,i)-near))
    if(x0>x1||z0>z1)return
    const n=this.corners.length
    this.corners.push(a,b,c,d,e,f,g,h,i)
    const flat=abs((d-a)*(i-c)-(g-a)*(f-c))>=1e-6
    for(let x=x0;x<=x1;x++)for(let z=z0;z<=z1;z++){
      this.grid[x*cells+z].push(n)
      if(flat)this.level[x*cells+z].push(n)
    }
  }
  private cell(x:number,z:number){
    const u=floor(x-this.x+reach),v=floor(z-this.z+reach)
    return u<0||v<0||u>=cells||v>=cells?undefined:this.level[u*cells+v]
  }
  /** Height of the triangle at `n` above a point, or NaN beside it. */
  private rise(n:number,x:number,z:number){
    const t=this.corners
    const ax=t[n]-x,az=t[n+2]-z,bx=t[n+3]-x,bz=t[n+5]-z,cx=t[n+6]-x,cz=t[n+8]-z
    const u=bx*cz-cx*bz,v=cx*az-ax*cz,w=ax*bz-bx*az,area=u+v+w
    if(!area||(area>0?u<0||v<0||w<0:u>0||v>0||w>0))return NaN
    return (u*t[n+1]+v*t[n+4]+w*t[n+7])/area
  }
  /** The highest surface at a point that is not above `top`. */
  floor(x:number,z:number,top:number){
    let best=-Infinity
    for(const n of this.cell(x,z)??[]){
      const y=this.rise(n,x,z)
      if(y<=top&&y>best)best=y
    }
    return best
  }
  /** The lowest surface at a point that is not below `from`. */
  ceiling(x:number,z:number,from:number){
    let best=Infinity
    for(const n of this.cell(x,z)??[]){
      const y=this.rise(n,x,z)
      if(y>=from&&y<best)best=y
    }
    return best
  }
  /** The nearest thing between two heights within `r` of a point: its
   * distance and the place it touches. Zero distance: the point is inside. */
  touch(x:number,z:number,lo:number,hi:number,r:number):[number,number,number]|undefined{
    let best=r*r,bx=0,bz=0,hit=false
    const t=this.corners,seen=new Set<number>(),poly:number[]=[]
    for(let u=floor(x-r-this.x+reach);u<=floor(x+r-this.x+reach);u++)
      for(let v=floor(z-r-this.z+reach);v<=floor(z+r-this.z+reach);v++){
        if(u<0||v<0||u>=cells||v>=cells)continue
        for(const n of this.grid[u*cells+v]){
          if(seen.has(n))continue
          seen.add(n)
          const y0=t[n+1],y1=t[n+4],y2=t[n+7]
          if(y0<=lo&&y1<=lo&&y2<=lo||y0>=hi&&y1>=hi&&y2>=hi)continue
          if(min(t[n],t[n+3],t[n+6])>x+r||max(t[n],t[n+3],t[n+6])<x-r||
            min(t[n+2],t[n+5],t[n+8])>z+r||max(t[n+2],t[n+5],t[n+8])<z-r)continue
          // The part of the triangle between the two heights, seen from above.
          poly.length=0
          for(let i=0;i<9;i+=3){
            const j=(i+3)%9
            const ax=t[n+i]-x,ay=t[n+i+1],az=t[n+i+2]-z,cx=t[n+j]-x,cy=t[n+j+1],cz=t[n+j+2]-z
            if(ay>=lo&&ay<=hi)poly.push(ax,az)
            const cut=(y:number)=>{
              if((ay<y)===(cy<y))return
              const k=(y-ay)/(cy-ay)
              poly.push(ax+(cx-ax)*k,az+(cz-az)*k)
            }
            if(ay<cy){cut(lo);cut(hi)}else{cut(hi);cut(lo)}
          }
          let left=false,right=false,area=0
          for(let i=0;i<poly.length;i+=2){
            const j=(i+2)%poly.length
            const ax=poly[i],az=poly[i+1],ex=poly[j]-ax,ez=poly[j+1]-az
            const cross=ax*ez-az*ex
            area+=cross
            if(cross>0)left=true
            if(cross<0)right=true
            const long=ex*ex+ez*ez
            const k=long>0?min(1,max(0,-(ax*ex+az*ez)/long)):0
            const qx=ax+ex*k,qz=az+ez*k,d=qx*qx+qz*qz
            if(d<best){best=d;bx=qx;bz=qz;hit=true}
          }
          if(abs(area)>1e-6&&left!==right)return [0,x,z]
        }
      }
    return hit?[sqrt(best),x+bx,z+bz]:undefined
  }
}
