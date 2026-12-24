import rasterio,math
from lib import *
M=C+'geo/GBM_v1_e125_n40_e130_n35.tif'
def patch(x0,z0,x1,z1,res=2.0):
    """네모 안을 res m 격자로: 위성 판독 건물 여부."""
    with rasterio.open(M) as s:
        xs=np.arange(x0+res/2,x1,res); zs=np.arange(z0+res/2,z1,res)
        i,_=~s.transform*(6378137*np.radians(126.978+xs/88400),0*xs); _,j=~s.transform*(0*zs,6378137*np.arcsinh(np.tan(np.radians(37.566-zs/110990))))
        i=i.astype(int);j=j.astype(int); w=rasterio.windows.Window(i.min(),j.min(),i.max()-i.min()+1,j.max()-j.min()+1)
        a=s.read(1,window=w)>0
        return a[np.ix_(j-j.min(),i-i.min())]
