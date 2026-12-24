"""위성 판독 윤곽을 건물답게: 뭉친 덩어리 나누기, 네모로 다듬기."""
from lib import *
import math
LANE=2.0
def rect(p):
    """가장 작은 네모: 중심, 폭, 길이, 각(폭 방향), 채운 비율. 긴 변이 길이."""
    r=geo.minimum_rotated_rectangle(p); c=geo.get_coordinates(r)
    if len(c)<5: return None
    a,b=c[1]-c[0],c[2]-c[1]; w,l=math.hypot(*a),math.hypot(*b)
    if w>l: a,b,w,l=b,-a,l,w
    m=c[:4].mean(0)
    return m[0],m[1],w,l,math.atan2(a[1],a[0]),p.area/max(w*l,1e-6)
def split(p,big,unit,out,depth=0):
    """덩어리를 짧은 변을 따라 자른다. 자른 자리에는 골목 폭을 비운다."""
    r=rect(p)
    if r is None: return
    x,z,w,l,t,f=r
    if depth>7 or (p.area<=big and (f>.62 or p.area<=big*.45)): out.append(p); return
    # 길이 방향으로 나눈다. 오목한 자리가 있으면 그 자리에서.
    n=max(2,round(l/unit)) if depth==0 and f>.75 else 2
    ux,uz=-math.sin(t),math.cos(t); vx,vz=math.cos(t),math.sin(t)
    def bar(s,h): 
        q=[(s-h,-99),(s+h,-99),(s+h,99),(s-h,99)]; k=max(w,l)
        return geo.Polygon([(x+ux*a+vx*b/99*k,z+uz*a+vz*b/99*k) for a,b in q])
    if n==2:
        best=min((geo.length(geo.intersection(p,geo.LineString([(x+ux*s-vx*w,z+uz*s-vz*w),(x+ux*s+vx*w,z+uz*s+vz*w)])))+abs(s)*.12,s) for s in np.linspace(-l*.28,l*.28,9))
        cuts=[best[1]]
    else: cuts=[(i/n-.5)*l for i in range(1,n)]
    q=geo.difference(p,geo.union_all([bar(s,LANE/2) for s in cuts]))
    for g in geo.get_parts(q):
        if g.area>24: split(g,big,unit,out,depth+1)
def tidy(p):
    """[x,z,w,l,yaw(천분의 1 rad)] 과 모서리를 지킨 고리(또는 None)."""
    r=rect(p)
    if r is None: return None
    x,z,w,l,t,f=r
    if f>=.8:
        k=math.sqrt(f/max(f,.93)) if f<.93 else 1   # 둥근 모서리로 줄어든 만큼만 넓이를 맞춘다
        return [x,z,w*k,l*k,t],None
    # ㄱ자, ㄷ자: 축에 맞춘 계단꼴로
    c,s=math.cos(-t),math.sin(-t); q=geo.get_coordinates(geo.simplify(p,1.2))-[x,z]
    u=np.stack((q[:,0]*c-q[:,1]*s,q[:,0]*s+q[:,1]*c),1)
    e=np.diff(u,axis=0); keep=np.hypot(*e.T)>1.5
    out=[]
    ax=[]
    for i in np.flatnonzero(keep):
        h=abs(e[i][0])>abs(e[i][1]); m=(u[i]+u[i+1])/2; v=m[1] if h else m[0]
        L=np.hypot(*e[i])
        if ax and ax[-1][0]==h: a=ax[-1]; ax[-1]=(h,(a[1]*a[2]+v*L)/(a[2]+L),a[2]+L)
        else: ax.append((h,v,L))
    if len(ax)>1 and ax[0][0]==ax[-1][0]:
        a,b=ax[0],ax.pop(); ax[0]=(a[0],(a[1]*a[2]+b[1]*b[2])/(a[2]+b[2]),a[2]+b[2])
    if len(ax)<6 or len(ax)%2: return [x,z,w*math.sqrt(f),l*math.sqrt(f),t],None
    for i in range(len(ax)):
        a,b=ax[i-1],ax[i]; out.append((b[1],a[1]) if a[0] else (a[1],b[1]))
    g=geo.Polygon(out)
    if not g.is_valid or abs(g.area/p.area-1)>.25: return [x,z,w*math.sqrt(f),l*math.sqrt(f),t],None
    c,s=math.cos(t),math.sin(t); o=np.array(out)
    return [x,z,w,l,t],np.stack((o[:,0]*c-o[:,1]*s,o[:,0]*s+o[:,1]*c),1)
