  float whole=vPart.w,srt=whole>59.5&&whole<89.5?1.:0.;
  float part=whole-20.*srt;
  vec3 place=vPlace;
  float grime=0.,cabinLit=0.,supply=1.,rough=vPart.x/255.,metal=vPart.y/255.;
  vec3 paint=diffuseColor.rgb;
  // 유리를 지나 밖으로 보이는 객실의 밝기. express-body.glsl과 같다.
  vec3 paneLit=vec3(0.);
  float paneSide=0.;
  vec3 BASE=mix(vec3(.735,.735,.715),vec3(.735,.695,.580),srt);
  vec3 ACCENT=mix(vec3(.100,.128,.470),vec3(.066,.023,.051),srt);
  vec3 ROOF=mix(vec3(.066,.068,.074),vec3(.042,.041,.046),srt);
  const vec3 INKED=vec3(.012,.013,.016);
  float fine=cloud(place.zy*vec2(2.1,5.))*.6+cloud(place.zy*vec2(17.,3.))*.4;
  if(part>39.5&&part<40.5){
    float d=place.z+11.35,y=place.y,x=abs(place.x);
    float hole=powerGlass(place,d);
    if(hole<0.)discard;
    // 대차 자리. 앞쪽은 치마가 비스듬히 끝난다.
    float fall=max(0.,.78-y);
    if(y<.78&&((d>4.35-fall*.95&&d<7.75+fall*.75)||(d>18.2-fall*.7&&d<21.75+fall*.3)))discard;
    paint=BASE;
    vec3 skirt=mix(vec3(.410,.425,.440),vec3(.225,.250,.270),srt);
    float cover=noseCover(place,d);
    float side=step(.72,x);
    float lines=0.;
    if(srt<.5){
      float low=2.13+.58*smoothstep(2.3,5.6,d);
      float blue=plate(vec2(d,y),vec2(-9.,low),vec2(8.05,9.),.26);
      paint=mix(paint,ACCENT,inside(blue));
      paint=mix(paint,ACCENT,inside(max(20.9-d,1.35-y)));
    }else{
      float low=2.09+1.17*(1.-pow(1.-knee(1.7,5.7,d),1.6));
      paint=mix(paint,ACCENT,inside(low-y));
      // 앞에서 가늘게 시작해 옆면을 따라 올라가는 띠와 가는 줄
      float bend=1.-knee(5.66,7.6,d);
      float middle=d<5.66?2.54-.22*(5.66-d)-.09*pow(max(0.,2.8-d),1.6):2.71-.17*bend*bend;
      paint=mix(paint,ACCENT,side*inside(max(abs(y-middle)-.052*knee(1.3,2.9,d),1.5-d)));
      paint=mix(paint,INKED,side*seam(max(abs(y-middle-.05-.05*knee(1.5,3.,d))-.001,1.7-d),.011));
    }
    // 앞유리 둘레와 지붕 가운데의 검은 면
    float mask=max(x-.835-mix(.15,.02,srt)*knee(4.2,6.4,d),3.15-y);
    mask=max(mask,d-8.05);
    float corner=windscreen(place,d)-.055;
    paint=mix(paint,ROOF,inside(min(corner,mask)));
    // 옆창 둘레의 검은 면
    vec2 q=vec2(d,y);
    float black;
    if(srt<.5){
      black=max(max(edgeOf(q,vec2(3.17,2.32),vec2(5.02,2.72)),edgeOf(q,vec2(5.02,2.72),vec2(4.90,3.27))),max(edgeOf(q,vec2(4.90,3.27),vec2(4.19,3.09)),edgeOf(q,vec2(4.19,3.09),vec2(2.75,2.40))));
      black=max(black,edgeOf(q,vec2(2.75,2.40),vec2(3.17,2.32)));
    }else{
      black=max(max(edgeOf(q,vec2(3.45,2.68),vec2(3.86,2.43)),edgeOf(q,vec2(3.86,2.43),vec2(5.10,2.62))),max(edgeOf(q,vec2(5.10,2.62),vec2(5.66,2.92)),edgeOf(q,vec2(5.66,2.92),vec2(5.95,3.22))));
      black=max(black,max(edgeOf(q,vec2(5.95,3.22),vec2(4.30,3.08)),edgeOf(q,vec2(4.30,3.08),vec2(3.45,2.68))));
    }
    paint=mix(paint,vec3(.030,.032,.035),side*inside(black-.02));
    // 여닫는 유리의 틀과 등집의 검은 테
    paint=mix(paint,vec3(.21,.22,.23),side*seam(openingPane(q)-.026,.013)*inside(black));
    paint=mix(paint,INKED,inside(lampEye(place,d)-mix(.010,.024,srt)));
    // 치마
    float hem=srt>.5?.78:.76+.37*pow(knee(2.5,1.07,d),1.3);
    paint=mix(paint,skirt,inside(y-hem));
    if(srt<.5)paint=mix(paint,skirt,inside(cover));
    // 앞의 이음선
    lines=max(lines,seam(cover,.009));
    if(y<1.36&&d<1.5)lines=max(lines,seam(x,.0035)*.8);
    float lid=2.095-.105*knee(1.35,1.97,d);
    if(d<1.97)lines=max(lines,seam(y-lid,.006)*step(.30,lampEye(place,d)+.32));
    lines=max(lines,side*seam(plate(q,vec2(1.95,1.04),vec2(2.75,2.02),.09),.0055));
    if(y<1.04)lines=max(lines,side*seam(d-2.36-.05*(1.04-y),.006));
    if(y<.78)lines=max(lines,side*seam(d-3.62+.05*(.78-y),.004));
    float hatch=max(max(edgeOf(q,vec2(1.36,.46),vec2(1.86,.44)),edgeOf(q,vec2(1.86,.44),vec2(1.85,.76))),max(edgeOf(q,vec2(1.85,.76),vec2(1.50,.87)),edgeOf(q,vec2(1.50,.87),vec2(1.36,.46))));
    lines=max(lines,side*seam(hatch-.02,.005));
    lines=max(lines,side*seam(plate(q,vec2(3.72,1.10),vec2(4.00,1.47),.05),.0045));
    paint=mix(paint,INKED,side*inside(plate(q,vec2(3.85,1.25),vec2(3.88,1.33),.005)));
    lines=max(lines,side*seam(plate(q,vec2(3.10,1.04),vec2(3.18,1.33),.02),.003));
    // 나사 머리
    if(x>.72&&y>1.&&y<2.&&d>1.9&&d<2.8){
      vec2 k=abs(q-vec2(2.35,1.53))-vec2(.34,.425);
      paint=mix(paint,INKED,inside(length(k)-.012));
    }
    lines=max(lines,seam(d-5.66,.006)*step(.78,y));
    lines=max(lines,side*seam(max(abs(y-3.20),abs(d-6.85)-1.19),.004));
    // 기관사 문: 위가 좁다.
    float lean=.09*knee(2.72,2.80,y);
    float door=plate(vec2(abs(d-6.70),y),vec2(-1.,.94),vec2(.285-lean*.8,3.06),.02);
    lines=max(lines,side*seam(door,.008));
    paint=mix(paint,vec3(.27,.275,.28),side*inside(plate(q,vec2(6.415,.945),vec2(6.985,1.155),.01)));
    paint=mix(paint,vec3(.16,.155,.145),side*inside(plate(q,vec2(6.46,1.23),vec2(6.66,1.43),.02)));
    // 기기실의 골판. 브레이크 먼지가 골을 따라 흘러내린다.
    float panel=plate(q,vec2(7.72,1.47),vec2(20.45,2.53),.012);
    vec3 screen=mix(vec3(.330,.312,.262),vec3(.500,.476,.405),slats(d,.050,.32));
    float rust=smoothstep(.30,.95,cloud(vec2(d*3.1,y*.35))*.6+cloud(vec2(d*13.,y*.8))*.4+.16*(2.2-y));
    screen*=mix(vec3(1.),vec3(.80,.66,.46),.65*rust);
    paint=mix(paint,screen,side*inside(panel));
    lines=max(lines,side*seam(panel,.010));
    lines=max(lines,side*seam(panel+.055,.003)*.5);
    // 지붕 옆의 흡기 살 열 칸
    float vent=plate(q,vec2(8.20,3.31),vec2(19.25,3.83),.03);
    vec3 dark=mix(vec3(.010),vec3(.052),1.-slats(y,.052,.5));
    dark=mix(dark,vec3(.028),1.-smoothstep(.02,.05,abs(fract((d-8.20)/1.105+.5)-.5)*1.105));
    paint=mix(paint,dark,side*inside(vent));
    if(d>8.05&&d<20.9&&y>3.29)paint=mix(paint,srt>.5?ACCENT:ROOF*1.2,1.-side*inside(vent));
    if(y>3.875&&d>5.7)paint=mix(vec3(.105,.108,.112),vec3(.150),fine)*mix(.7,1.,1.-seam(abs(fract((d-5.7)/2.1+.5)-.5)*2.1,.012));
    // 앞의 통풍: 산천은 점 구멍, SRT는 비스듬한 살
    if(d<2.2&&y>1.37&&y<1.86){
      float u=mix(.385,.60,(y-1.40)/.40)-.060-x;
      if(srt<.5){
        vec2 g=vec2(u/.042,(y-1.415)/.046);
        vec2 cell=floor(g+.5);
        float wide=floor(5.4-3.6*knee(1.50,1.82,y)+.5);
        // 멀어지면 점이 회색으로 고르게 옅어진다.
        float px=max(length(fwidth(place.xy))*.7,.0001);
        if(cell.x>-.5&&cell.x<wide&&cell.y>-.5&&cell.y<9.5)
          paint=mix(paint,INKED,.72*clamp((.0098-length((g-cell)*vec2(.042,.046)))/px+.5,0.,1.)*min(1.,.0196/px));
      }else{
        float grille=max(max(-u,u-.205),max(1.435-y,y-1.60));
        paint=mix(paint,mix(INKED,BASE*.9,slats(u,.041,.52)),inside(grille));
      }
    }
    // 치마 뒤쪽의 점검 뚜껑과 둥근 표식
    if(y<.78&&d>8.){
      float u=(d-8.3)/1.95;
      lines=max(lines,seam((fract(u)-.5)*1.95,.005)*.8);
    }
    paint=mix(paint,INKED,lines*.85);
    // 벌레 자국, 아래로 갈수록 짙은 먼지
    grime=.05+.42*smoothstep(1.55,.30,y)*(.45+.55*fine)+.10*smoothstep(3.3,4.1,y);
    grime+=.16*smoothstep(9.,20.,d)*smoothstep(2.4,.9,y)*(.4+.6*fine);
    grime+=.08*smoothstep(1.9,.2,d)*step(.93,speck(floor(place.xy*vec2(150.))))*step(.7,y);
    rough=mix(.20,.55,grime);metal=.04;
    if(y>3.9&&d>5.7)rough=.6;
  }else if(part>40.5&&part<44.5){
    float leafed=step(43.5,part),style=leafed>.5?0.:part-41.;
    float y=place.y,z=place.z,face=reach(style),m=doorMiddle(style);
    vec2 q=vec2(z,y);
    float opening=plate(q,vec2(m-.59,.725),vec2(m+.59,3.19),.075);
    if(leafed<.5){
      if((srt>.5?bayPane(place,style):bandPane(place,style))<0.||opening<0.&&abs(place.x)>.9)discard;
      // 관절 대차 자리: 옆 치마가 둥글게 들린다.
      float e=face-abs(z),fall=max(0.,.745-y);
      if(style<.5||z<0.){
        if(y<.745&&e<1.72+fall*1.75-fall*fall*.6)discard;
        if(e<.72-(y-.745)*1.05-.12*smoothstep(.8,1.05,y)&&y<1.06)discard;
      }else if(y<.745&&z>5.85-fall*.8&&z<10.05+fall*.3)discard;
    }else if(doorGlass(place,style)<0.)discard;
    paint=BASE;
    float lines=0.;
    vec3 skirt=mix(vec3(.610,.605,.580),vec3(.225,.250,.270),srt);
    if(srt<.5){
      // 문 쪽 끝의 넓은 파란 면과 반대쪽 끝의 좁은 파란 면
      float stop=m+1.58-.34*pow(knee(3.0,1.35,y),1.6);
      float near=plate(q,vec2(-20.,1.35),vec2(stop,9.),.22);
      float far=max(face-(style>.5?2.3:2.15)-z,1.35-y);
      paint=mix(paint,ACCENT,inside(min(near,far)));
      if(leafed<.5)paint=mix(paint,vec3(.012),inside(bandPane(place,style)-.012));
    }else{
      float low=2.93+.28*knee(face-1.30,face-1.95,abs(z));
      paint=mix(paint,ACCENT,inside(low-y));
      paint=mix(paint,ACCENT,inside(abs(y-2.695)-.052));
      paint=mix(paint,INKED,seam(y-2.80,.011));
      if(leafed<.5)paint=mix(paint,vec3(.012),inside(bayPane(place,style)-.026));
      // 문의 둥근 창을 두르는 가는 줄
      if(leafed>.5)lines=max(lines,seam(doorGlass(place,style)-.055,.004));
    }
    if(y>mix(3.425,3.455,srt)&&(srt>.5||abs(z)<face-2.1&&z>m+1.6))paint=mix(paint,srt>.5?vec3(.060,.055,.060):vec3(.42,.42,.41),smoothstep(3.425,3.44,y));
    paint=mix(paint,skirt,inside(y-.745));
    if(leafed<.5){
      lines=max(lines,seam(opening-.012,.012));
      lines=max(lines,seam(y-3.30,.002)*.4);
      if(y<.745){
        // 문 뒤의 비스듬한 이음과 점검 뚜껑
        lines=max(lines,seam(z-(m+1.36+.5*smoothstep(.35,.70,y)),.005));
        if(z>m+2.4)lines=max(lines,seam((fract((z-m)/1.72)-.5)*1.72,.0045));
        if(srt>.5||style<.5){
          float louver=plate(q,vec2(1.2,.40),vec2(2.5,.66),.02);
          paint=mix(paint,mix(paint*.25,paint*1.05,slats(z+y*.7,.065,.5)),inside(louver));
        }
      }
    }else{
      paint=mix(paint,INKED,1.-inside(opening-.007));
      // 손잡이 홈
      paint=mix(paint,vec3(.30),inside(plate(q,vec2(m-.545,1.12),vec2(m-.475,1.36),.03)));
      paint=mix(paint,INKED,seam(plate(q,vec2(m-.545,1.12),vec2(m-.475,1.36),.03),.004));
    }
    float rim=doorGlass(place,style);
    if(leafed>.5)paint=mix(paint,vec3(.24,.25,.26),inside(rim-.028));
    paint=mix(paint,INKED,lines*.85);
    float leak=smoothstep(.55,.95,cloud(vec2(z*5.,y*.5)))*smoothstep(3.3,2.6,y);
    grime=.035+.36*smoothstep(1.15,.32,y)*(.4+.6*fine)+.09*leak+.28*smoothstep(3.40,3.47,y)*(.5+.5*fine);
    grime+=.22*smoothstep(1.4,.0,face-abs(z))*smoothstep(1.5,.7,y);
    rough=mix(.20,.6,grime);metal=.04;
  }else if(part>44.5&&part<45.5){
    // 운전실 안벽: 창보다 조금 크게 비우고, 창틀 둘레와 천장은 어두운 판이다.
    float d=place.z+11.35;
    if(place.y<2.43&&d>2.6||place.y<2.14||min(windscreen(place,d),cabWindow(place,d))<-.026)discard;
    float frame=min(windscreen(place,d),cabWindow(place,d));
    paint=mix(vec3(.330,.345,.350),vec3(.420,.430,.430),smoothstep(3.05,3.10,place.y));
    // 천장 판의 나눔과 창 둘레의 짙은 고무
    float panel=max(seam(abs(d-3.62),.003),seam(abs(d-4.55),.003));
    if(place.y>3.05)panel=max(panel,max(seam(abs(place.x)-.42,.003),seam(place.y-3.075,.003)));
    paint*=1.-.6*panel;
    paint=mix(paint,vec3(.030,.032,.035),1.-smoothstep(.030,.036,frame));
    cabinLit=1.;supply=innerLamps.y;
  }else if(part>47.5&&part<49.5){
    // 문간의 안벽: 겉판의 뒷면을 가리고 문 자리만 비운다.
    float m=doorMiddle(step(48.5,part));
    if(plate(place.zy,vec2(m-.59,.725),vec2(m+.59,3.19),.075)<.004)discard;
    paint=mix(vec3(.680,.700,.710),vec3(.690,.600,.450),srt);
    cabinLit=1.;supply=innerLamps.x;
  }else if(part>49.5&&part<52.5){
    // 객실 안쪽 벽: 겉의 창보다 조금 작게 뚫려 있다.
    float style=step(50.5,part);
    float hole=bayPane(place,style);
    if(hole<-.010)discard;
    float opening=plate(place.zy,vec2(doorMiddle(style)-.57,.7),vec2(doorMiddle(style)+.57,3.14),.06);
    if(opening<0.)discard;
    paint*=mix(1.,.70,smoothstep(.04,.0,hole));
    // 창 사이 기둥의 세로 이음
    paint*=1.-.35*seam((fract((place.z-firstBay(style)+.255)/1.78)-.5)*1.78-.89,.003);
    cabinLit=1.;supply=innerLamps.x;
  }else if(part>.5&&part<1.5||part>4.5&&part<13.5){
    // 1 객실, 5 운전실, 6 안내 표시, 7 운전대의 화면과 단추, 8 점무늬 천, 9 마름모 천, 10 머리 덮개, 11 점무늬 깔개, 12 고리무늬 깔개, 13 특실의 점무늬 천
    cabinLit=1.;
    if(part>7.5){
      // 기운 등받이와 방석을 한 식으로 두른다.
      // 옆을 보는 면은 z와 y로 펴서 무늬가 늘어지지 않게 한다.
      vec3 lie=normalize(cross(dFdx(place),dFdy(place)));
      // 뒤쪽 위를 보는 면(등받이 윗면)에서는 y+z가 거의 변하지 않으므로 y-z로 편다.
      vec2 q=abs(lie.x)>.72?place.zy:vec2(place.x,lie.y*lie.z>.02?place.y-place.z:place.y+place.z);
      if(part<8.5||part>12.5){
        // 앉은 자리의 털이 누워 희끗하고, 그 위에 가는 점이 흩어져 있다.
        // 닳은 자리는 등받이와 방석의 가운데다. 의자의 가운데는 sancheon.rs의 places와 같다.
        float middle=part>12.5?(place.x<-.3?-1.02:place.x<.72?.42:1.02):sign(place.x)*(abs(place.x)>.8225?1.08:.565);
        float off=abs(place.x-middle)+.05*(cloud(q*7.)-.5);
        float worn=(1.-smoothstep(.05,.20,off))*(place.y>1.62?1.-smoothstep(.10,.32,abs(place.y-1.86)):1.);
        worn*=(1.-smoothstep(.6,.8,abs(lie.x)))*(.65+.35*cloud(q*13.));
        paint=mix(paint*.88,paint*1.6+vec3(.160,.140,.148),.9*worn);
        vec2 g=q/.021;
        g.x+=.5*mod(floor(g.y),2.);
        vec2 cell=floor(g);
        vec2 at=vec2(speck(cell),speck(cell+7.))*.5-.25;
        // 화소의 크기는 칸에서 끊기지 않는 q로 잰다. 점이 화소보다 작아지면 옅어진다.
        float px=clamp(length(fwidth(q))*.7,.0001,.02),away=length(fract(g)-.5-at)*.021;
        float ink=clamp((.0016-away)/px+.5,0.,1.)*min(1.,.0032/px);
        paint=mix(paint,paint*1.9+vec3(.050,.034,.044),ink*(.35+.45*speck(cell+3.)));
      }else if(part>10.5){
        // 깔개의 거친 털과 무늬. 멀어지면 무늬가 옅어진다.
        paint*=mix(.80,1.14,cloud(q*170.)*.5+cloud(q*9.)*.5);
        float px=max(length(fwidth(q))*.7,.0001);
        if(part<11.5){
          vec2 g=q/.062;
          g.x+=.5*mod(floor(g.y),2.);
          vec2 away=abs(fract(g)-.5)*.062;
          paint=mix(paint,vec3(.105,.018,.050),.85*clamp((.0065-max(away.x,away.y))/px+.5,0.,1.)*min(1.,.013/px));
        }else{
          vec2 g=q/vec2(.105,.080);
          g.x+=.5*mod(floor(g.y),2.);
          vec2 cell=floor(g);
          vec2 away=abs((fract(g)-.5)*vec2(.105,.080));
          float ring=length(vec2(max(away.x-.018,0.),away.y))-.021;
          float shown=.35+.65*step(.45,speck(cell));
          paint=mix(paint,paint*2.6+vec3(.012,.008,.004),.7*shown*clamp((.0016-abs(ring))/px+.5,0.,1.)*min(1.,.0032/px));
        }
      }else if(part>9.5){
        // 얇은 부직포: 세로로 진 주름과 비쳐 보이는 천
        float fold=cloud(q*vec2(23.,5.))*.6+cloud(q*vec2(61.,17.))*.4;
        paint*=mix(.76,1.06,fold);
      }else{
        vec2 g=vec2(q.x+q.y,q.x-q.y)/.026;
        float line=max(slats(g.x,1.,.80),slats(g.y,1.,.80));
        paint*=mix(.90,1.22,line)*mix(.90,1.08,cloud(q*6.));
      }
    }
    supply=part<1.5||part>7.5?innerLamps.x:part<5.5?innerLamps.y:part<6.5?outerLamps.w:innerLamps.z;
  }else if(part>89.5&&part<93.5){
    // 간단한 모형: 속 없이 창만 어둡게 칠하고 객실 불빛을 비친다. 93은 운전실이라 어두운 내장만 옅게 비친다.
    float glow=part>92.5?0.:1.;
    float band=smoothstep(2.18,2.44,place.y);
    paint=mix(vec3(.018,.022,.026),vec3(.10,.095,.085),band*glow);
    cabinLit=.55*glow;supply=innerLamps.x;rough=.08;metal=.0;
    paneLit=glow>.5?supply*vPart.y/255.*mix(vec3(.055,.055,.052),vec3(.185,.183,.172),band):vec3(.016,.011,.005);
    paneSide=glow*supply*vPart.x/255.;
  }else{
    grime=part<.5?.58*smoothstep(1.35,.35,place.y)*(.5+.5*fine):0.;
  }
  vec3 dust=mix(vec3(.155,.132,.100),vec3(.070,.062,.052),fine);
  paint=mix(paint,dust,clamp(grime,0.,.85));
  diffuseColor.rgb=paint;
  if(cabinLit>0.){
    totalEmissiveRadiance=paint*vPart.z/32.*cabinLit*supply;
    // 등을 끄면 창으로 든 바깥 빛만 받는다.
    diffuseColor.rgb*=mix(part>5.5&&part<7.5?.08:part>4.5&&part<5.5||part>44.5&&part<45.5?1.:.6,.25,supply);
  }
  if(paneLit.r>0.){
    totalEmissiveRadiance=paneLit;
    // 운전실의 벽은 큰 창으로 든 바깥빛을 받아 낮에 밝다.
    if(part>92.5)diffuseColor.rgb=vec3(.045);
    if(paneSide>0.){
      float skim=min(1.,.1/max(abs(dot(normalize(vNormal),normalize(vViewPosition))),.1));
      totalEmissiveRadiance=mix(paneLit,paneSide*vec3(1.,.99,.94),skim);
      diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.58*paneSide),skim);
    }
  }
  // 등: 2 전조등, 3 후미등, 4 옆의 표지등
  if(part>1.5&&part<4.5){
    float on=part<2.5?outerLamps.x:part<3.5?outerLamps.y:outerLamps.z;
    totalEmissiveRadiance=diffuseColor.rgb*vPart.z/32.*on;
    diffuseColor.rgb*=mix(part>2.5&&part<3.5?.16:.55,.12,on);
  }
