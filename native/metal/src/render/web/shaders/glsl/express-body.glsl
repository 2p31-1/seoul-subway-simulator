  float part=vPart.w;
  vec3 place=vPlace;
  float grime=0.,cabinLit=0.,rough=vPart.x/255.,metal=vPart.y/255.;
  vec3 paint=diffuseColor.rgb;
  // 유리를 지나 밖으로 보이는 객실의 밝기. 실제 객실을 그린 그림에서 잰 평균(0.11)에 맞춘다. 객실 등은 낮에도 켜져 있어
  // 낮과 밤에 같다. 전에는 낮에만 꺼져, 모형이 바뀔 때 창이 켜지는 것처럼 보였다.
  // paneSide는 비스듬히 본 창의 밝기다. 차종의 값은 거칠기와 금속의 칸에 있다(`express/parts.rs`의 `far_pane`).
  vec3 paneLit=vec3(0.);
  float paneSide=0.;
  const vec3 IVORY=vec3(.628,.612,.556),BLUE=vec3(.086,.170,.440),TEAL=vec3(.018,.555,.465);
  const vec3 SCARLET=vec3(.46,.020,.030),SKIRT=vec3(.088,.086,.080),ROOF=vec3(.262,.246,.226),INKED=vec3(.012,.013,.016);
  float fine=cloud(place.zy*vec2(2.1,5.))*.6+cloud(place.zy*vec2(17.,3.))*.4;
  if(part>9.5&&part<10.5){
    // 동력차의 겉
    float d=place.z+11.35,y=place.y,x=abs(place.x);
    float hole=powerGlass(place,d);
    if(hole<0.)discard;
    // 대차 자리
    for(int k=0;k<2;k++){
      float c=k==0?5.64:19.86;
      if(y<.80&&abs(d-c)<2.12-max(0.,y-.55)*.9)discard;
    }
    paint=IVORY;
    // 앞유리 둘레와 지붕은 회색이다.
    float grey=max(2.66-y,2.55-d);
    grey=max(grey,min(d-5.42,3.50-y));
    paint=mix(paint,ROOF,inside(grey));
    // 보닛의 파란 면: 등 사이에서 시작해 앞유리 밑을 지나 옆창 아래에서 가늘어진다.
    float flare=.27+.98*pow(knee(1.86,2.44,y),1.7);
    float low=mix(2.36,2.665,knee(2.5,4.95,d));
    float blue=max(max(y-2.70,max(1.86-y,d-4.95)),min(x-flare,max(low-y,2.5-d)));
    paint=mix(paint,BLUE,inside(blue));
    // 지붕 옆을 따라오다 옆창 뒤에서 내려오는 띠
    float arc=3.46-.42*pow(1.-knee(5.36,6.7,d),2.2);
    paint=mix(paint,BLUE,inside(max(abs(y-arc)-.062,5.42-d)));
    // 앞유리 밑의 검은 살
    if(d<3.5)paint=mix(paint,mix(INKED,ROOF*.5,slats(place.x,.21,.10)),inside(max(abs(y-2.645)-.045,x-1.08)));
    // 치마와 허리띠
    paint=mix(paint,SKIRT,inside(y-.815));
    paint=mix(paint,BLUE,inside(abs(y-.885)-.066));
    float lines=0.;
    // 연결기 덮개
    // 위 가장자리는 흡기구 밑에서 한 단 올라가고, 옆은 띠를 지나 둥글게 돌아 밑에서 앞으로 간다.
    float lid=y-.058*(1.-smoothstep(.245,.300,x));
    lines=max(lines,seam(plate(vec2(d,lid),vec2(-2.,.37),vec2(1.76,1.50),.555),.008));
    if(d<1.7&&y<1.5)lines=max(lines,seam(x,.0035)*.7);
    lines=max(lines,seam(d-4.27,.006)*step(.8,y));
    lines=max(lines,seam(d-7.22,.005)*step(.8,y)*step(y,3.4));
    lines=max(lines,seam(d-17.72,.006)*step(.8,y));
    float side=step(.75,x);
    lines=max(lines,side*seam(plate(vec2(d,y),vec2(2.36,1.20),vec2(3.02,2.10),.15),.006));
    lines=max(lines,side*seam(plate(vec2(d,y),vec2(3.24,1.17),vec2(3.52,1.60),.09),.005));
    lines=max(lines,side*seam(plate(vec2(d,y),vec2(1.24,1.06),vec2(1.52,1.27),.03),.005));
    // 등 사이의 통풍 살
    float grille=plate(vec2(place.x,y),vec2(-.245,1.62),vec2(.245,1.88),.05);
    if(d<2.2){
      paint=mix(paint,mix(vec3(.03),vec3(.42,.415,.39),slats(place.x,.049,.5)),inside(grille));
      lines=max(lines,seam(grille,.004));
    }
    // 기관사 문
    float door=max(plate(vec2(d,y),vec2(6.36,.99),vec2(7.06,3.17),.05),(abs(d-6.71)+(y-2.62)*.34-.35)*.95);
    lines=max(lines,side*seam(door,.011));
    float sill=plate(vec2(d,y),vec2(6.60,1.18),vec2(6.84,1.39),.02);
    paint=mix(paint,vec3(.34,.33,.31),side*inside(sill));
    lines=max(lines,side*seam(sill,.006));
    // 기기실의 골판
    float panel=plate(vec2(d,y),vec2(7.36,1.62),vec2(17.58,2.70),.02);
    float ribs=slats(d,.052,.42);
    vec3 screen=mix(vec3(.24,.232,.212),vec3(.47,.458,.425),ribs);
    // 브레이크 먼지와 녹물이 골을 따라 흘러내린다.
    float rust=smoothstep(.30,.95,cloud(vec2(d*3.1,y*.35))*.6+cloud(vec2(d*13.,y*.8))*.4+.18*(2.4-y));
    screen=mix(screen,screen*vec3(.92,.70,.44),.40*rust);
    paint=mix(paint,screen,side*inside(panel));
    lines=max(lines,side*seam(panel,.012));
    // 지붕 옆의 흡기 살
    float vented=0.;
    for(int k=0;k<2;k++){
      vec2 a=k==0?vec2(7.80,3.58):vec2(20.0,3.58),b=k==0?vec2(12.6,3.98):vec2(22.0,3.98);
      float vent=plate(vec2(d,y),a,b,.02);
      vec3 dark=mix(vec3(.012),vec3(.085),1.-slats(y,.055,.5));
      dark=mix(dark,ROOF,1.-smoothstep(.02,.05,abs(fract((d-a.x)/.8+.5)-.5)*.8));
      paint=mix(paint,dark,side*inside(vent));
      vented=max(vented,side*inside(vent));
    }
    // 치마의 점검 뚜껑과 이음
    if(y<.8){
      lines=max(lines,seam(abs(d-3.0),.005));
      float u=(d-8.0)/1.92;
      if(u>0.&&u<5.)lines=max(lines,seam((fract(u)-.5)*1.92,.006));
    }
    paint=mix(paint,INKED,lines*.85);
    // 앞쪽의 벌레 자국, 아래로 갈수록 짙은 먼지
    grime=.10+.72*smoothstep(1.9,.40,y)*(.45+.55*fine)+.34*smoothstep(3.4,4.1,y)*(.5+.5*fine);
    grime+=.25*smoothstep(1.9,.2,d)*step(.975,speck(floor(place.xy*vec2(140.))))*step(1.,y)*(1.-smoothstep(.2,.9,fwidth(y)*140.));
    rough=mix(mix(.24,.55,grime),.95,vented);metal=.05;
  }else if(part>10.5&&part<16.5){
    // 객차의 겉과 여닫는 문짝. 11 중간차, 12 끝 객차, 13 특실, 14 문짝, 15 특실 문짝, 16 먼 끝 객차의 문짝
    float style=part>11.5&&part<12.5||part>15.5?1.:part>12.5&&part<13.5?2.:0.;
    float leafed=step(13.5,part);
    float y=place.y,z=place.z,stop=style==1.?10.57:9.07,middle=doorMiddle(style);
    float opening=plate(place.zy,vec2(middle-.45,.79),vec2(middle+.45,3.16),.045);
    if(leafed<.5){
      if(trailerGlass(place,style)<0.||opening<0.&&abs(place.x)>.9)discard;
      float well=style==1.&&z<0.?abs(z+7.93)-2.12:z<0.?-7.10-z:z-(stop+.28-2.25);
      if(y<.80&&well+max(0.,y-.55)*.9>0.&&(style!=1.||z>0.))discard;
      if(style==1.&&z<0.&&y<.80&&well+max(0.,y-.55)*.9<0.)discard;
      // 관절 옆의 아래 모서리는 공기 스프링이 보이게 비어 있다.
      if((style!=1.||z>0.)&&plate(vec2(stop-abs(z),y),vec2(-1.,-1.),vec2(.34,1.18),.13)<0.)discard;
    }else if(doorGlass(place,style)<0.)discard;
    // 문 둘레는 청록이고 특실만 붉다.
    vec3 accent=style==2.||part>14.5&&part<15.5?SCARLET:TEAL;
    paint=IVORY;
    paint=mix(paint,BLUE,inside(max(abs(y-2.14)-.38,(style==1.?middle-.85:-20.)-z)));
    // 문 둘레의 청록 면. 뒤쪽 가장자리는 비스듬하다.
    float lean=.03*(y-.95)/2.4;
    float jamb=max(max(middle-1.02+lean-z,z-(middle-.45)),.95-y);
    paint=mix(paint,accent,inside(leafed>.5?abs(z-(middle-.36))-.09:jamb));
    if(leafed<.5)paint=mix(paint,accent,inside(max(max(middle-.5-z,z-middle-.45),3.16-y))*step(y,3.33));
    if(y>3.325)paint=mix(paint,mix(BLUE,ROOF*1.25,inside(3.415-y)),inside(3.325-y));
    if(y>3.42){
      float x=abs(place.x);
      paint=ROOF*1.35*mix(.62,1.,slats(x,.115,.10));
    }
    paint=mix(paint,SKIRT,inside(y-.81));
    paint=mix(paint,BLUE,inside(abs(y-.878)-.068));
    float lines=0.;
    if(leafed<.5){
      // 문짝이 밀려 나오는 홈과 열리는 자리
      lines=max(lines,seam(opening,.012));
      lines=max(lines,seam(max(abs(y-2.72),z-20.),.002)*.35);
      if(style==1.){
        // 끝 객차의 동력실: 흡기 골판 셋
        for(int k=0;k<3;k++){
          float a=-10.42+float(k)*1.17;
          float panel=plate(place.zy,vec2(a,1.13),vec2(a+1.06,2.28),.02);
          vec3 screen=mix(vec3(.24,.232,.212),vec3(.47,.458,.425),slats(z,.052,.42));
          float rust=smoothstep(.35,.95,cloud(vec2(z*3.7,y*.4))+.15*(2.-y));
          screen=mix(screen,screen*vec3(.92,.72,.47),.7*rust);
          paint=mix(paint,screen,inside(panel));
          lines=max(lines,seam(panel,.012));
        }
      }
      // 치마의 점검 뚜껑
      if(y<.8&&abs(z)<7.){
        lines=max(lines,seam((fract(z/1.55)-.5)*1.55,.005));
        float louver=plate(vec2(abs(z-1.3),y),vec2(.0,.36),vec2(.9,.70),.02);
        paint=mix(paint,paint*mix(.25,1.1,slats(y,.045,.5)),inside(louver));
      }
      // 표기 자리의 가는 틀
      lines=max(lines,.55*seam(plate(place.zy,vec2(2.2,.98),vec2(3.3,1.34),.01),.003));
    }else{
      lines=max(lines,seam(opening+.004,.010));
      float card=plate(place.zy,vec2(middle+.18,1.42),vec2(middle+.31,1.68),.02);
      paint=mix(paint,vec3(.78),inside(card));
      lines=max(lines,.7*seam(card,.004));
      paint=mix(paint,INKED,inside(plate(place.zy,vec2(middle+.215,1.55),vec2(middle+.275,1.65),.012)));
      float key=length(place.zy-vec2(middle+.245,1.24));
      paint=mix(paint,vec3(.40),inside(key-.030));
      paint=mix(paint,INKED,inside(key-.013));
    }
    paint=mix(paint,INKED,lines*.85);
    float leak=smoothstep(.55,.95,cloud(vec2(z*13.,y*.5)))*smoothstep(3.3,2.6,y);
    grime=.08+.80*smoothstep(1.75,.40,y)*(.35+.65*fine)+.07*leak+.62*smoothstep(3.38,3.47,y)*(.45+.55*fine);
    grime+=.25*smoothstep(1.4,.0,stop-abs(z))*smoothstep(1.6,.8,y);
    rough=mix(.25,.6,grime);metal=.05;
  }else if(part>19.5&&part<22.5){
    // 객실 안쪽 벽: 겉의 창보다 조금 작게 뚫려 있다.
    float style=part-20.;
    float hole=trailerGlass(place,style);
    if(hole<-.012)discard;
    float opening=plate(place.zy,vec2(doorMiddle(style)-.43,.8),vec2(doorMiddle(style)+.43,3.10),.04);
    if(opening<0.)discard;
    // 선반 밑의 전구색 등이 창 위에서 아래로 번진다.
    paint=mix(paint,vec3(1.,.80,.52)*1.2,.55*smoothstep(2.12,2.60,place.y));
    paint*=mix(1.,.55,smoothstep(.035,.0,hole)*.6);
    cabinLit=1.;
  }else if(part>22.5&&part<23.5){
    // KTX 운전실의 옆벽과 천장: 창만 뚫고, 창 둘레는 검은 틀, 앞유리 위는 어두운 덮개다.
    float d=place.z+11.35,hole=powerGlass(place,d);
    if(hole<-.004)discard;
    paint=mix(paint,vec3(.016,.017,.019),1.-smoothstep(.028,.032,hole));
    paint*=mix(1.,.72,smoothstep(2.72,2.68,place.y));
    float joint=seam(d-4.40,.003)+seam(place.y-3.40,.003)*step(4.4,d);
    paint*=1.-.6*clamp(joint,0.,1.);
    cabinLit=1.;
  }else if(part>23.5&&part<24.5){
    cabinLit=1.; // KTX 운전실의 책상과 계기
  }else if(part>24.5&&part<25.5){
    // KTX 좌석의 벨벳: 결이 눌린 얼룩과 엇갈린 작은 점
    // 면을 따라 펴는 방향은 기운 쪽에 맞춘다. 반대로 펴면 등받이 윗면에서 늘어난다.
    vec3 face=normalize(cross(dFdx(place),dFdy(place)));
    float along=face.y*face.z>.1?-.9:.9;
    vec2 q=vec2(place.x,place.y+place.z*along)/.024;
    float px=max(fwidth(q.x)+fwidth(q.y),.001);
    q.x+=.5*mod(floor(q.y),2.);
    // 옆면에서는 점이 길게 늘어나므로 지운다.
    float mark=(1.-smoothstep(.035,.035+px,length(fract(q)-.5)))*(1.-smoothstep(.12,.35,px))*(1.-smoothstep(.25,.5,abs(face.x)));
    paint*=.84+.32*cloud(vec2(place.x*8.,(place.y+place.z)*6.));
    paint=mix(paint,vec3(.12,.13,.10),.5*mark);
    cabinLit=1.;
  }else if(part>25.5&&part<26.5){
    // 요철 고무 바닥: 엇갈린 둥근 단추
    vec2 q=place.xz/vec2(.044,.038);
    float px=max(fwidth(q.x)+fwidth(q.y),.001);
    q.x+=.5*mod(floor(q.y),2.);
    float r=length(fract(q)-.5),seen=1.-smoothstep(.35,.9,px);
    float stud=1.-smoothstep(.30,.30+px,r),rim=stud-(1.-smoothstep(.24,.24+px,r));
    paint*=1.+seen*(.16*(stud-.28)-.34*rim);
    paint*=.86+.26*cloud(place.xz*vec2(2.6,1.1));
    cabinLit=1.;
  }else if(part>26.5&&part<27.5){
    // 벽 아래와 선반 밑의 펠트
    vec2 q=vec2(place.z,place.y+place.x);
    float seen=1.-smoothstep(.4,1.2,fwidth(q.x*170.)+fwidth(q.y*170.));
    paint*=.93+.12*cloud(q*vec2(38.,46.))+.36*seen*(cloud(q*170.)-.5);
    cabinLit=1.;
  }else if(part>.5&&part<1.5){
    cabinLit=1.;
  }else if(part>29.5&&part<33.5||part>34.5){
    // 간단한 모형: 속 없이 창만 어둡게 칠하고 객실 불빛을 비친다. 33과 35는 운전실이라 어두운 내장만 옅게 비친다.
    float glow=part>32.5&&part<34.5?0.:1.;
    float band=smoothstep(2.18,2.44,place.y);
    paint=mix(vec3(.018,.022,.026),vec3(.10,.095,.080),band*glow);
    cabinLit=.55*glow;rough=.08;metal=.0;
    if(part<32.5){
      paneLit=step(.5,vPart.z)*vPart.y/255.*mix(vec3(.055,.055,.052),vec3(.185,.183,.172),band);
      paneSide=step(.5,vPart.z)*vPart.x/255.;
    }else paneLit=vec3(.016,.011,.005);
  }else{
    // 34는 색을 그대로 둔 먼 창이다. 위아래 두 층에 창이 있어 높이로 나누지 않는다.
    if(part>33.5){
      paneLit=step(.5,vPart.z)*vPart.y/255.*vec3(.120,.119,.112);
      paneSide=step(.5,vPart.z)*vPart.x/255.;
      rough=.12;metal=.1;
    }
    grime=part<.5||part>33.5?.42*smoothstep(1.4,.2,place.y)*(.4+.6*fine):0.;
  }
  vec3 dust=mix(vec3(.155,.132,.100),vec3(.070,.062,.052),fine);
  paint=mix(paint,dust,clamp(grime,0.,.85));
  diffuseColor.rgb=paint;
  if(cabinLit>0.){
    totalEmissiveRadiance=paint*vPart.z/32.*cabinLit;
    // 운전실은 큰 창으로 바깥빛이 들고, 객실은 거의 등만 받는다.
    diffuseColor.rgb*=part>22.5&&part<24.5?.85:.25;
  }
  if(paneLit.r>0.){
    totalEmissiveRadiance=paneLit;
    if(part>33.5&&part<34.5)diffuseColor.rgb*=.25;
    // 운전실의 벽은 큰 창으로 든 바깥빛을 받아 낮에 밝다.
    else if(part>32.5)diffuseColor.rgb=vec3(.045);
    // 옆창으로는 앞유리로 든 빛을 받은 안벽이 바로 보여 더 밝다. 밝기 칸이 1이면 옆창이고, 2면 KTX처럼 한 장이라 가장 가까운 창으로 가른다.
    if(part>32.5&&part<33.5&&vPart.z>.5){
      float d=place.z+11.35;
      if(vPart.z<1.5||cabWindow(place,d)<min(windscreen(place,d),quarter(place,d)))diffuseColor.rgb=vec3(.21);
    }
    if(paneSide>0.){
      // 비스듬히 보면 좌석이 아니라 창틀의 안쪽과 기둥의 옆면이 창을 고르게 채운다. 그 깊이는 창 폭의 10분의 1쯤이다.
      float skim=min(1.,.1/max(abs(dot(normalize(vNormal),normalize(vViewPosition))),.1));
      totalEmissiveRadiance=mix(paneLit,paneSide*vec3(1.,.99,.94),skim);
      diffuseColor.rgb=mix(diffuseColor.rgb,vec3(.58*paneSide),skim);
      // front가 1/255이면 무궁화호의 맨 뒤 문이다. 똑바로 보면 어두운 통로뿐이고, 비스듬할수록 안쪽 벽이 창을 채운다(기울기 .04에서 .59까지).
      // 거친 면으로 두어 뒤따르는 우리 전조등이 되비치지 않는다.
      if(part<32.5&&vPart.y<1.5){
        float c=max(abs(dot(normalize(vNormal),normalize(vViewPosition))),.1);
        totalEmissiveRadiance=paneSide*vec3(1.,.99,.94)*clamp((sqrt(max(1.-c*c,0.))/c-.04)/.55,0.,1.);
        diffuseColor.rgb=vec3(.0024);rough=.5;
      }
    }
  }
  // 등: 2 전조등, 3 후미등, 4 늘 켜진 것
  if(part>1.5&&part<4.5){
    float on=part<2.5?1.-tailLamps:part<3.5?tailLamps:1.;
    totalEmissiveRadiance=diffuseColor.rgb*vPart.z/32.*on;
    diffuseColor.rgb*=mix(part>2.5&&part<3.5?.16:.55,.12,on);
  }
