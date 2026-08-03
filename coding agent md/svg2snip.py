# Emit per-state, token-coloured SVG snippets (tight viewBox) for the Layer
# Manager glyphs, to be rasterised at runtime by resvg. Splits each source SVG's
# two states by x-region; maps source colours to THEME tokens (§4).
import re, os
ICON = r"C:\Users\hsili\Desktop\autorasm logo\icons"
NUMRE = re.compile(r'[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?')
def nums(s): return [float(x) for x in NUMRE.findall(s)]

def flat_cubic(p0,c1,c2,p3,out,n=8):
    for k in range(1,n+1):
        t=k/n; u=1-t
        out.append((u*u*u*p0[0]+3*u*u*t*c1[0]+3*u*t*t*c2[0]+t*t*t*p3[0],
                    u*u*u*p0[1]+3*u*u*t*c1[1]+3*u*t*t*c2[1]+t*t*t*p3[1]))
def path_pts(d):
    toks=re.findall(r'[MmLlHhVvCcSsQqTtAaZz]|[-+]?(?:\d*\.\d+|\d+\.?)(?:[eE][-+]?\d+)?',d)
    i=0;cx=cy=sx=sy=0.0;pts=[];cmd=None;pc2=None
    def nx():
        nonlocal i;v=float(toks[i]);i+=1;return v
    while i<len(toks):
        if re.match(r'[A-Za-z]',toks[i]):cmd=toks[i];i+=1
        if cmd in('M','m'):
            x=nx();y=nx()
            if cmd=='m':x+=cx;y+=cy
            cx,cy=x,y;sx,sy=x,y;pts.append((cx,cy));cmd='L' if cmd=='M' else 'l'
        elif cmd in('L','l'):
            x=nx();y=nx()
            if cmd=='l':x+=cx;y+=cy
            cx,cy=x,y;pts.append((cx,cy))
        elif cmd in('H','h'):
            x=nx()
            if cmd=='h':x+=cx
            cx=x;pts.append((cx,cy))
        elif cmd in('V','v'):
            y=nx()
            if cmd=='v':y+=cy
            cy=y;pts.append((cx,cy))
        elif cmd in('C','c'):
            a=nx();b=nx();c2=nx();d2=nx();x=nx();y=nx()
            if cmd=='c':a+=cx;b+=cy;c2+=cx;d2+=cy;x+=cx;y+=cy
            flat_cubic((cx,cy),(a,b),(c2,d2),(x,y),pts);pc2=(c2,d2);cx,cy=x,y
        elif cmd in('S','s'):
            c2=nx();d2=nx();x=nx();y=nx()
            if cmd=='s':c2+=cx;d2+=cy;x+=cx;y+=cy
            c1=(2*cx-pc2[0],2*cy-pc2[1]) if pc2 else (cx,cy)
            flat_cubic((cx,cy),c1,(c2,d2),(x,y),pts);pc2=(c2,d2);cx,cy=x,y
        elif cmd in('Z','z'):
            pts.append((sx,sy));cx,cy=sx,sy
        else:i+=1
    return pts

def load(name):
    svg=open(os.path.join(ICON,name),encoding='utf-8').read()
    els=[]  # (cls, tag, raw, pts)
    for cls,d in re.findall(r'<path[^>]*class="(st\d+)"[^>]*\sd="([^"]+)"',svg,re.S):
        els.append((cls,'path',d,path_pts(d)))
    for cls,p in re.findall(r'<polygon[^>]*class="(st\d+)"[^>]*points="([^"]+)"',svg,re.S):
        v=nums(p);pl=[(v[k],v[k+1]) for k in range(0,len(v)-1,2)];els.append((cls,'polygon',p,pl))
    for cls,p in re.findall(r'<polyline[^>]*class="(st\d+)"[^>]*points="([^"]+)"',svg,re.S):
        v=nums(p);pl=[(v[k],v[k+1]) for k in range(0,len(v)-1,2)];els.append((cls,'polyline',p,pl))
    return els
def cxof(pts): return sum(p[0] for p in pts)/len(pts)

def elem_svg(tag,raw,color,stroke):
    if stroke:
        if tag=='path':
            return f'<path fill="none" stroke="{color}" stroke-width="6" stroke-linecap="round" d="{raw}"/>'
        return f'<polyline fill="none" stroke="{color}" stroke-width="6" points="{raw}"/>'
    if tag=='polygon': return f'<polygon fill="{color}" points="{raw}"/>'
    if tag=='polyline': return f'<polyline fill="{color}" points="{raw}"/>'
    return f'<path fill="{color}" d="{raw}"/>'

def make_svg(chosen):
    # chosen: list of (tag, raw, color, stroke, pts)
    xs=[p[0] for _,_,_,_,pts in chosen for p in pts]; ys=[p[1] for _,_,_,_,pts in chosen for p in pts]
    pad=3.0
    minx,miny,maxx,maxy=min(xs)-pad,min(ys)-pad,max(xs)+pad,max(ys)+pad
    w=maxx-minx; h=maxy-miny
    body="".join(elem_svg(t,raw,c,s) for t,raw,c,s,_ in chosen)
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{minx:.2f} {miny:.2f} {w:.2f} {h:.2f}">{body}</svg>'

out={}

# ON / OFF ---------------------------------------------------------------
els=load("on-off rev 1.svg")
on=[];off=[]
for cls,tag,raw,pts in els:
    if cxof(pts)>230:  # ON side (amber bulb+sparkle=st0, base=st1)
        col="#DBAA31" if cls=="st0" else "#93A1AC"
        on.append((tag,raw,col,False,pts))
    else:
        off.append((tag,raw,"#93A1AC",False,pts))
out["SVG_ON"]=make_svg(on); out["SVG_OFF"]=make_svg(off)

# FREEZE -----------------------------------------------------------------
# Frozen = owner's standalone snowflake (freeze.svg, single cyan path). Thawed =
# the teardrop+flake right side of freeze-unfreeze (unchanged). The flake and the
# teardrop both aspect-fit to the same square cell height, so they render at a
# matched size (owner: "size matched with the current unfreeze glyph").
fl=load("freeze.svg")
fr=[(tag,raw,"#00E5FF",False,pts) for cls,tag,raw,pts in fl]
els=load("freeze-unfreeze.svg")
th=[]
for cls,tag,raw,pts in els:
    if cxof(pts)>=395:  # thawed: st0 drop muted, st1 flake surface1
        col="#93A1AC" if cls=="st0" else "#1A2430"
        th.append((tag,raw,col,False,pts))
out["SVG_FROZEN"]=make_svg(fr); out["SVG_THAWED"]=make_svg(th)

# LOCK -------------------------------------------------------------------
# Owner ref image: the CLOSED padlock (right side, both shackle legs down) is
# the LOCKED state; the left (ajar shackle) is UNLOCKED. Split x>=305 → locked.
els=load("lock-unlock rev1.svg")
lk=[];un=[]
for cls,tag,raw,pts in els:
    # Muted grey (owner: like the no-plot / unfreeze glyph), not near-white.
    col="#93A1AC" if cls=="st0" else "#1A2430"
    (lk if cxof(pts)>=305 else un).append((tag,raw,col,False,pts))
out["SVG_LOCKED"]=make_svg(lk); out["SVG_UNLOCKED"]=make_svg(un)

# CHECK (v1 filled contour; white, tinted at draw) ----------------------
els=load("check mark v1 copy.svg")
chk=[(tag,raw,"#FFFFFF",False,pts) for cls,tag,raw,pts in els]  # filled path
out["SVG_CHECK"]=make_svg(chk)

# CLOSE / DELETE (white, tinted at draw) --------------------------------
els=load("close- delete .svg")
cl=[(tag,raw,"#FFFFFF",False,pts) for cls,tag,raw,pts in els]
out["SVG_CLOSE"]=make_svg(cl)

# TOOLBAR — stack base + SEPARATE big badges (recomposed at render time,
# badge ~⅔ the cell bottom-right, matching the owner design image) ------
rev2=load("layer status rev2.svg")
COLMAP={'st0':'#C7D0DA','st1':'#C7D0DA','st2':'#DBAA31','st3':'#E5484D','st4':'#00E5FF','st5':'#FFFFFF'}
def pick(region, classes):
    ch=[]
    for cls,tag,raw,pts in rev2:
        cxx=cxof(pts)
        if region=='new' and cxx>=210: continue
        if region=='cur' and not(210<=cxx<400): continue
        if region=='del' and cxx<400: continue
        if cls not in classes: continue
        ch.append((tag,raw,COLMAP[cls],(tag=='polyline'),pts))
    return make_svg(ch)
out["SVG_STACK"]=pick('new',{'st0','st1'})          # ink paper stack
out["SVG_SPARKLE"]=pick('new',{'st2'})              # amber sparkle badge
out["SVG_BADGE_CUR"]=pick('cur',{'st4','st5'})      # cyan circle + white check
out["SVG_BADGE_DEL"]=pick('del',{'st3'})            # red x badge

# emit Rust ------------------------------------------------------------
lines=["// AUTO-GENERATED from owner Layer SVGs (svg2snip.py). Token-coloured",
       "// snippets rasterised at runtime by resvg. Do not edit by hand.",""]
for k in ["SVG_ON","SVG_OFF","SVG_FROZEN","SVG_THAWED","SVG_LOCKED","SVG_UNLOCKED",
          "SVG_CHECK","SVG_CLOSE","SVG_STACK","SVG_SPARKLE","SVG_BADGE_CUR","SVG_BADGE_DEL"]:
    lines.append(f'pub const {k}: &str = r##"{out[k]}"##;')
open(r"D:\HSI_cad_Rust-AutoRASM\cad_app\src\layer_glyphs.rs","w",encoding="utf-8",newline="\n").write("\n".join(lines)+"\n")
for k in out: print(k, len(out[k]),"chars")
