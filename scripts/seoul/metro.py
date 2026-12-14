"""Reconcile regional branches, missing platforms and express tracks in extract.py."""
import math

pairs={
    'Ka': (19425645,19425646),'Kb':(7527496,7527497),'Kc':(5993212,5993211),'KcY':(12623857,12623856),
    'KcS':(8667955,8667956),'KcN':(10922025,10922027),'KcD':(13487300,13487302),
    'Kd':(11625556,11634612),'Ke':(7919000,2911378),'Kf':(8656357,8656358),
    'KfG':(8656364,8656359),'Kg':(6060963,12814871),'Kh':(6462562,6462563),
    'Ki':(16244688,16244687),'Kj':(7530880,7530881),'KjD':(13738410,13738411),'Kp':(7701183,9931363),'Kk':(6064093,3573517),
    'Kl':(7533582,7533583),'Km':(10092720,10092719),'Kn':(14191877,14191876),
    'Ko':(18828089,18828088),'KoS':(17413294,17413296),
    'Xe':(9961459,9961460),'Xd':(6064114,6064115),'XdS':(11651118,11651119),
    'X1L':(10685419,10685420),'X1N':(15044580,15044499),
    'X9':(9079536,4784126),'X1':(8820538,8820537),'X1S':(10685370,10685371),'X4':(10727607,10727608),
}

def project(path,xy):
    def candidate(i,p,q):
        dx,dy=q[0]-p[0],q[1]-p[1]
        f=min(1,max(0,((xy[0]-p[0])*dx+(xy[1]-p[1])*dy)/(dx*dx+dy*dy or 1)))
        pos=[round(p[0]+dx*f,1),round(p[1]+dy*f,1)]
        return math.dist(pos,xy),i+f,pos
    _,u,pos=min(candidate(i,p,q) for i,(p,q) in enumerate(zip(path,path[1:])))
    return u,pos

def piece(path,a,b):
    lo,p=a
    hi,q=b
    assert lo<hi,(a,b)
    return [p,*path[math.floor(lo)+1:math.ceil(hi)],q]

def insert(line,after,name,xy):
    path=line[after][2]
    point=project(path,xy)
    line[after][2]=piece(path,(0,path[0]),point)
    line.insert(after+1,[name,'',piece(path,point,(len(path)-1,path[-1]))])

def extend(routes,data,english):
    english.update(dict(zip('가평 강촌 공항화물청사 굴봉산 김유정 남춘천 백양리 상천 신둔도예촌 여주 오빈 운서 원덕 이천 청평 춘천 성남'.split(),
      'Gapyeong|Gangchon|Cargo Terminal|Gulbongsan|Gimyujeong|Namchuncheon|Baegyang-ri|Sangcheon|Sindundoyechon|Yeoju|Obin|Unseo|Wondeok|Icheon|Cheongpyeong|Chuncheon|Seongnam'.split('|'))))
    def names(line):
        return [t[0].split('(')[0].strip() for t in line]
    data['Kc'][0][19][0]='가좌'
    data['Kl'][0][6][0]='삼양사거리'
    for i in (0,1):
        data['Ke'][i][3 if not i else -4][0]='디지털미디어시티'
        data['Kl'][i][11 if not i else 1][0]='보문'
        for key in ('Kh','KoS'):
            line=data[key][i]
            insert(line,len(line)-2 if i else 0,'성남',((127.12055-126.978)*88400,(37.566-37.39433)*110990))
    for key in ('Kc','KcS','Ki'):
        f,b=data[key]
        insert(b,names(b).index('곡산'),'백마',f[names(f).index('백마')][2][0])
    # Direction-specific stop nodes at Wonjong and Dongtan lie ~400 m
    # apart. Re-centre on the station along the existing railway geometry.
    for line in data['Ki']:
        i=names(line).index('원종')
        line[i-1][2].extend(line.pop(i)[2][1:])
        insert(line,i-1,'원종',(-15304,4645))
    f,b=data['KoS']
    path=f[-2][2]
    f[-2][2]=piece(path,(0,path[0]),project(path,(10400,40517)))
    f[-1][2]=f[-2][2][-1:]
    b[0][2].insert(0,[10349,40517])
    f,b=data['Kc']
    path=data.pop('KcY')[1][0][2]
    extension=piece(path,(0,path[0]),project(path,b[0][2][0]))
    b.insert(0,['지평','',[*extension[:-1],b[0][2][0]]])
    f[-1][2].extend(extension[-2::-1])
    f.append(['지평','',[extension[0]]])
    if names(data['KcD'][1])[0]=='임진강':
        f=data['KcD'][0]
        data['KcD'][1]=[['도라산','',f[0][2][::-1]],['임진강','',f[0][2][:1]]]
    def number(k,i):
        if k=='KjD':k='Kj'
        if k=='Kp':return str(101+i)
        if k in ('Kc','KcS','KcN','KcD'):
            if k=='KcS' and i>19:return ['P314','P313'][i-20]
            if k=='KcD':return 'K'+str(336+i)
            return 'K'+str(335-i if k=='KcN' else 335+i if i<20 else 292-i if i<24 else i+86)
        if k=='Ke':return ['A01','A02','A03','A04','A042','A05','A06','A07','A071','A072','A08','A09','A10','A11'][i]
        if k=='KfG':return '119' if not i else 'P'+str(121+i)
        if k=='Kf' and i<5:return ['124','123','K119','K120','K121'][i]
        if k=='Kg':return 'D'+str(4+i+int(i>6))
        if k=='Kh':return 'K410' if not i else 'K410-1' if i==1 else 'K'+str(409+i)
        if k=='Ki' and i<6:return 'K'+str(343+i)
        if k=='Kj':return 'U'+str(110+i+int(i>=4))
        if k=='Ka' and i<3:return 'I'+str(107+i)
        pre,num={'Ka':('I',107),'Kb':('I',201),'Kd':('K',209),'Kf':('P',117),'Ki':('S',7),'Kk':('Y',110),'Kl':('S',110),
                 'Km':('G',100),'Kn':('S',401),'Ko':('A',100),'KoS':('A',106)}[k]
        return pre+str(num+i)
    for k,(f,b) in data.items():
        if k.startswith('X'):continue
        assert names(f)==names(b)[::-1],k
        stops=[[number(k,i),s,english.get(s,s)] for i,s in enumerate(names(f))]
        routes[k]=dict(stops=stops,forward=[p for _,_,p in f[:-1]],back=[p for _,_,p in b[:-1]])
    for key,relation,field in [
        ('K1','X1','fast'),('K1S','X1S','fast'),('K4','X4','fast'),('K9','X9','fast'),
        ('Ke','Xe','fast'),('Kd','Xd','fast'),('Kd','XdS','south'),
        ('K1S','X1L','limited'),('K1','X1N','north'),('K1S','X1N','north')]:
        route=routes[key]
        route[field]=[]
        for j,service in enumerate(data[relation]):
            path=[p for _,_,leg in service for p in leg[:-1]]+[service[-1][2][0]]
            stations=[s[1] for s in route['stops']][::1-2*j]
            a,b=stations.index(names(service)[0]),stations.index(names(service)[-1])
            local=route['back' if j else 'forward']
            cuts=[(0,path[0])]+[project(path,l[0]) for l in local[a+1:b]]+[(len(path)-1,path[-1])]
            legs=[piece(path,p,q) for p,q in zip(cuts,cuts[1:])]
            # Blend back to the local track outside the express relation.
            if a:legs[0][0]=local[a][0]
            if b<len(local):legs[-1][-1]=local[b][0]
            route[field].append([a,legs])
