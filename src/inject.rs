use crate::server::{to_json_string, UiPrefs};

pub const PIP_TOGGLE_JS: &str = "(()=>{const v=document.querySelector('video');if(!v)return;if(document.pictureInPictureElement){document.exitPictureInPicture().catch(()=>{});}else if(v.requestPictureInPicture){v.requestPictureInPicture().catch(()=>{});}})()";

pub const FULL_MEASURE_JS: &str = r#"(()=>{const el=document.documentElement;console.log("__ONIYA_FULL__:"+JSON.stringify({w:Math.max(el.scrollWidth||0,window.innerWidth||800),h:Math.max(el.scrollHeight||0,window.innerHeight||600)}));})();"#;

pub const CROP_OVERLAY_JS: &str = r#"(()=>{if(document.getElementById("__oniya_crop_ov"))return;
const ov=document.createElement("div");ov.id="__oniya_crop_ov";
ov.style.cssText="all:initial;position:fixed;inset:0;z-index:2147483647;cursor:crosshair;background:rgba(0,0,0,0.28);user-select:none;";
const box=document.createElement("div");
box.style.cssText="position:fixed;border:2px solid #3b82f6;background:rgba(59,130,246,0.14);box-shadow:0 0 0 9999px rgba(0,0,0,0.28);display:none;pointer-events:none;border-radius:4px;";
const tag=document.createElement("div");
tag.style.cssText="position:fixed;top:14px;left:50%;transform:translateX(-50%);padding:6px 12px;border-radius:999px;background:#111318;color:#fff;font:500 12px/1.2 sans-serif;box-shadow:0 6px 20px rgba(0,0,0,.35);pointer-events:none;";
tag.textContent="Drag to capture area · Esc to cancel";
ov.appendChild(box);ov.appendChild(tag);(document.documentElement||document.body).appendChild(ov);
let sx=0,sy=0,drag=false;
const cleanup=(ok)=>{window.removeEventListener("keydown",onKey,true);ov.remove();if(!ok)console.log("__ONIYA_CROP_CANCEL__");};
const onKey=(e)=>{if(e.key==="Escape"){e.preventDefault();cleanup(false);}};
window.addEventListener("keydown",onKey,true);
ov.addEventListener("mousedown",(e)=>{if(e.button!==0)return;drag=true;sx=e.clientX;sy=e.clientY;box.style.display="block";box.style.left=sx+"px";box.style.top=sy+"px";box.style.width="0";box.style.height="0";});
ov.addEventListener("mousemove",(e)=>{if(!drag)return;const lx=Math.min(sx,e.clientX),ty=Math.min(sy,e.clientY),rw=Math.abs(e.clientX-sx),rh=Math.abs(e.clientY-sy);box.style.left=lx+"px";box.style.top=ty+"px";box.style.width=rw+"px";box.style.height=rh+"px";tag.textContent=Math.round(rw)+" × "+Math.round(rh)+" px";});
ov.addEventListener("mouseup",(e)=>{if(!drag)return;drag=false;const lx=Math.min(sx,e.clientX),ty=Math.min(sy,e.clientY),rw=Math.abs(e.clientX-sx),rh=Math.abs(e.clientY-sy);const ok=rw>6&&rh>6;const vw=window.innerWidth||1,vh=window.innerHeight||1;const rect={x:Math.max(0,lx/vw),y:Math.max(0,ty/vh),w:Math.min(1,rw/vw),h:Math.min(1,rh/vh)};cleanup(ok);if(ok){requestAnimationFrame(()=>requestAnimationFrame(()=>{console.log("__ONIYA_CROP__:"+JSON.stringify(rect));}));}});
})();"#;

pub const SWIPE_NAV_JS: &str = r#"(()=>{if(window.__oniyaSwipeInit)return;window.__oniyaSwipeInit=true;
const host=document.createElement("div");host.style.cssText="all:initial;position:fixed;inset:0;pointer-events:none;z-index:2147483647";
const sh=host.attachShadow({mode:"open"});
const st=document.createElement("style");
st.textContent=`.p{position:fixed;top:50%;width:46px;height:46px;border-radius:999px;display:flex;align-items:center;justify-content:center;background:rgba(20,23,29,.88);color:#e2e8f0;box-shadow:0 10px 28px rgba(0,0,0,.38);backdrop-filter:blur(12px);opacity:0;transition:transform 280ms cubic-bezier(.34,1.56,.64,1),opacity 180ms ease,background 160ms ease,color 160ms ease}.p.l{left:-56px;transform:translate3d(0,-50%,0) scale(.75)}.p.r{right:-56px;transform:translate3d(0,-50%,0) scale(.75)}.p.ready{background:#2563eb;color:#fff}.p svg.ring{position:absolute;inset:0;width:46px;height:46px;transform:rotate(-90deg)}.p svg.ring circle{fill:none;stroke:rgba(255,255,255,.16);stroke-width:2.5}.p svg.ring circle.fg{stroke:#60a5fa;stroke-dasharray:126;stroke-dashoffset:126;stroke-linecap:round;transition:stroke 140ms ease}.p.ready svg.ring circle.fg{stroke:#fff}.p svg.arr{width:19px;height:19px;stroke:currentColor;fill:none;stroke-width:2.2;stroke-linecap:round;stroke-linejoin:round;position:relative;z-index:1}`;
sh.appendChild(st);
const mk=(cls,d)=>{const el=document.createElement("div");el.className="p "+cls;el.style.cssText=`position:fixed;top:50%;width:46px;height:46px;border-radius:999px;display:flex;align-items:center;justify-content:center;background:rgba(20,23,29,.88);color:rgb(226,232,240);box-shadow:0 10px 28px rgba(0,0,0,.38);opacity:0;pointer-events:none;${cls==="l"?"left:-56px":"right:-56px"}`;el.innerHTML=`<svg class="ring" width="46" height="46" fill="none" viewBox="0 0 46 46" style="position:absolute;inset:0;width:46px;height:46px;transform:rotate(-90deg)"><circle cx="23" cy="23" r="20" fill="none" stroke="rgba(255,255,255,.16)" stroke-width="2.5"/><circle class="fg" cx="23" cy="23" r="20" fill="none" stroke="rgb(96,165,250)" stroke-width="2.5" stroke-dasharray="126" stroke-dashoffset="126" stroke-linecap="round"/></svg><svg class="arr" width="19" height="19" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" viewBox="0 0 24 24" style="position:relative;z-index:1">${d}</svg>`;return el;};
const pl=mk("l",'<path d="M19 12H5"/><path d="m12 19-7-7 7-7"/>');
const pr=mk("r",'<path d="M5 12h14"/><path d="m12 5 7 7-7 7"/>');
const fgl=pl.querySelector(".fg"),fgr=pr.querySelector(".fg");
sh.appendChild(pl);sh.appendChild(pr);
(document.documentElement||document.body).appendChild(host);
const TH=155,C=126;let acc=0,dir=0,tmr=0,lock=0,wasReady=false;
const hide=(el,fg,side)=>{el.style.transition="";el.style.opacity="0";el.classList.remove("ready");el.style.transform="translate3d(0,-50%,0) scale(.75)";fg.style.strokeDashoffset=String(C);};
const upd=(el,fg,side,amt)=>{const raw=Math.min(1,amt/TH);const p=Math.pow(raw,0.78);const ready=amt>=TH;const dx=p*80+(ready?6:0);const sc=0.78+p*0.26+(ready&&!wasReady?0.08:0);el.style.transition=ready&&!wasReady?"transform 220ms cubic-bezier(.34,1.56,.64,1)":"none";el.style.opacity=String(Math.min(1,raw*1.35));el.style.transform=`translate3d(${side==="l"?dx:-dx}px,-50%,0) scale(${sc})`;el.classList.toggle("ready",ready);fg.style.strokeDashoffset=String(C*(1-raw));wasReady=ready;};
const reset=()=>{clearTimeout(tmr);const d=dir,a=Math.abs(acc);acc=0;dir=0;wasReady=false;if(a>=TH){lock=Date.now();if(d<0)history.back();else if(d>0)history.forward();}hide(pl,fgl,"l");hide(pr,fgr,"r");};
window.addEventListener("wheel",(e)=>{if(e.ctrlKey||Math.abs(e.deltaX)<=Math.abs(e.deltaY)*1.25)return;const now=Date.now();if(now-lock<650)return;const el=document.scrollingElement||document.documentElement;const maxX=Math.max(0,(el.scrollWidth||0)-(window.innerWidth||0));const atL=(el.scrollLeft||0)<=1;const atR=(el.scrollLeft||0)>=maxX-1;if((e.deltaX<0&&atL)||(e.deltaX>0&&atR)){dir=e.deltaX<0?-1:1;acc=dir<0?Math.min(0,acc+e.deltaX):Math.max(0,acc+e.deltaX);if(dir<0){hide(pr,fgr,"r");upd(pl,fgl,"l",Math.abs(acc));}else{hide(pl,fgl,"l");upd(pr,fgr,"r",Math.abs(acc));}clearTimeout(tmr);tmr=setTimeout(reset,160);}else if(dir!==0){reset();}},{passive:true});})();"#;

pub fn webpage_theme_js(dark: bool, enabled: bool) -> String {
    format!(
        r#"(()=>{{
const id="__oniya_web_theme";
const old=document.getElementById(id);
if(!{enabled}){{if(old)old.remove();document.documentElement.style.colorScheme="";return;}}
document.documentElement.style.colorScheme={dark}?"dark":"light";
if(!{dark}){{if(old)old.remove();return;}}
const bg=getComputedStyle(document.body||document.documentElement).backgroundColor||"";
const m=bg.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?/);
let isDark=false;
if(m){{const a=m[4]===undefined?1:parseFloat(m[4]);if(a>0.1){{const lum=(0.299*+m[1]+0.587*+m[2]+0.114*+m[3])/255;isDark=lum<0.45;}}}}
if(isDark){{if(old)old.remove();return;}}
if(!old){{
  const s=document.createElement("style");s.id=id;
  s.textContent="html{{background:#111318!important;filter:invert(1) hue-rotate(180deg)}}img,video,picture,canvas,svg,[style*='background-image']{{filter:invert(1) hue-rotate(180deg)}}#__oniya_corners{{filter:invert(1) hue-rotate(180deg)!important}}";
  (document.head||document.documentElement).appendChild(s);
}}
}})();"#,
        enabled = enabled,
        dark = dark
    )
}

pub fn force_font_js(font: &str) -> String {
    if font == "none" || font.is_empty() {
        return r#"(()=>{for(const id of["__oniya_force_font","__oniya_force_font_link"]){const e=document.getElementById(id);if(e)e.remove();}})();"#.into();
    }
    let (gf_name, stack, is_mono) = match font {
        "dm-sans" => (Some("DM Sans"), r#""DM Sans", system-ui, -apple-system, sans-serif"#.to_string(), false),
        "inter" => (Some("Inter"), r#""Inter", system-ui, -apple-system, sans-serif"#.to_string(), false),
        "jakarta" => (Some("Plus Jakarta Sans"), r#""Plus Jakarta Sans", system-ui, -apple-system, sans-serif"#.to_string(), false),
        "space-grotesk" => (Some("Space Grotesk"), r#""Space Grotesk", system-ui, -apple-system, sans-serif"#.to_string(), false),
        "jetbrains-mono" => (Some("JetBrains Mono"), r#""JetBrains Mono", ui-monospace, monospace"#.to_string(), true),
        "playfair" => (Some("Playfair Display"), r#""Playfair Display", Georgia, serif"#.to_string(), false),
        "system" => (None, r#"system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif"#.to_string(), false),
        "serif" => (None, r#"Georgia, "Times New Roman", serif"#.to_string(), false),
        "mono" => (None, r#"ui-monospace, "Cascadia Mono", Consolas, monospace"#.to_string(), true),
        other => {
            let name = other.strip_prefix("custom:").unwrap_or(other).trim();
            let clean: String = name
                .chars()
                .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-')
                .collect();
            if clean.is_empty() {
                return r#"(()=>{for(const id of["__oniya_force_font","__oniya_force_font_link"]){const e=document.getElementById(id);if(e)e.remove();}})();"#.into();
            }
            let stack = format!(r#""{clean}", system-ui, -apple-system, sans-serif"#);
            return build_force_font_script(Some(&clean), &stack, false);
        }
    };
    build_force_font_script(gf_name, &stack, is_mono)
}

fn build_force_font_script(gf_name: Option<&str>, stack: &str, is_mono: bool) -> String {
    let sel = if is_mono {
        r#"html, body, body *:not(i):not([class*="icon"]):not([class*="fa-"]):not(.material-icons)"#
    } else {
        r#"html, body, body *:not(i):not([class*="icon"]):not([class*="fa-"]):not(.material-icons):not(code):not(pre):not(kbd)"#
    };
    let link_js = match gf_name {
        Some(name) => {
            let q = name.replace(' ', "+");
            let href = format!("https://fonts.googleapis.com/css2?family={q}:wght@400;500;600;700&display=swap");
            format!(
                r#"let l=document.getElementById("__oniya_force_font_link");if(!l){{l=document.createElement("link");l.id="__oniya_force_font_link";l.rel="stylesheet";(document.head||document.documentElement).appendChild(l);}}l.href={href};"#,
                href = to_json_string(&href, "\"\"")
            )
        }
        None => r#"const l=document.getElementById("__oniya_force_font_link");if(l)l.remove();"#.into(),
    };
    format!(
        r#"(()=>{{
{link_js}
const id="__oniya_force_font";
let s=document.getElementById(id);
if(!s){{s=document.createElement("style");s.id=id;(document.head||document.documentElement).appendChild(s);}}
s.textContent={css};
}})();"#,
        link_js = link_js,
        css = to_json_string(&format!("{sel}{{font-family:{stack}!important}}"), "\"\"")
    )
}

pub fn webpage_corners_js(prefs: &UiPrefs) -> String {
    let is_vert = prefs.layout == "vertical" || prefs.position == "left" || prefs.position == "right";
    let swap_scroll = prefs.scrollbar == "left"
        || ((prefs.scrollbar == "auto" || prefs.scrollbar.is_empty()) && is_vert && prefs.position == "right");
    let hide_scroll = prefs.scrollbar == "none";
    let rtl_js = if hide_scroll {
        r#"let st=document.getElementById("__oniya_rtl_scroll");if(!st){st=document.createElement("style");st.id="__oniya_rtl_scroll";(document.head||document.documentElement).appendChild(st);}st.textContent="html,body{scrollbar-width:none!important}html::-webkit-scrollbar,body::-webkit-scrollbar{display:none!important;width:0!important;height:0!important}";"#
    } else if swap_scroll {
        r#"let st=document.getElementById("__oniya_rtl_scroll");if(!st){st=document.createElement("style");st.id="__oniya_rtl_scroll";(document.head||document.documentElement).appendChild(st);}st.textContent="html{overflow:hidden!important;height:100%!important}body{height:100%!important;overflow-y:auto!important;overflow-x:hidden!important;direction:rtl!important}body>*{direction:ltr!important}";"#
    } else {
        r#"const st=document.getElementById("__oniya_rtl_scroll");if(st)st.remove();"#
    };
    let r = prefs.corner_radius.clamp(0, 32);
    if r == 0 || (prefs.layout == "dock" && prefs.dock_float) {
        return format!(
            r#"(()=>{{{rtl_js}const e=document.getElementById("__oniya_corners");if(e)e.remove();}})();"#,
            rtl_js = rtl_js
        );
    }
    let strip = if prefs.dark {
        match prefs.accent.as_str() {
            "blue" => "#151923",
            "emerald" => "#131b19",
            "violet" => "#181523",
            "rose" => "#201419",
            "amber" => "#1e1913",
            _ if prefs.layout == "single" => "#14161b",
            _ => "#111318",
        }
    } else {
        match prefs.accent.as_str() {
            "blue" => "#dfe8f6",
            "emerald" => "#ddefea",
            "violet" => "#e8e6f6",
            "rose" => "#f5e4ea",
            "amber" => "#f5ece0",
            _ => "#eef0f3",
        }
    };
    let rim = if prefs.dark {
        "rgba(255,255,255,0.12)"
    } else {
        "rgba(15,23,42,0.12)"
    };
    let r_in = r.saturating_sub(1);
    let r_out = r + 1;
    let grad = |cx: &str, cy: &str| {
        format!(
            "background:radial-gradient(circle at {cx} {cy},transparent {r_in}px,{rim} {r}px,C {r_out}px)"
        )
    };
    let (c1, c2) = if is_vert {
        if prefs.position == "right" {
            (
                format!("top:0;right:0;{}", grad("0", &format!("{r}px"))),
                format!("bottom:0;right:0;{}", grad("0", "0")),
            )
        } else {
            (
                format!("top:0;left:0;{}", grad(&format!("{r}px"), &format!("{r}px"))),
                format!("bottom:0;left:0;{}", grad(&format!("{r}px"), "0")),
            )
        }
    } else if prefs.position == "bottom" {
        (
            format!("bottom:0;left:0;{}", grad(&format!("{r}px"), "0")),
            format!("bottom:0;right:0;{}", grad("0", "0")),
        )
    } else {
        (
            format!("top:0;left:0;{}", grad(&format!("{r}px"), &format!("{r}px"))),
            format!("top:0;right:0;{}", grad("0", &format!("{r}px"))),
        )
    };
    let s1 = c1.replace('C', strip);
    let s2 = c2.replace('C', strip);
    format!(
        r#"(()=>{{
{rtl_js}
const id="__oniya_corners";
let h=document.getElementById(id);
if(!h){{h=document.createElement("div");h.id=id;h.style.cssText="all:initial;position:fixed;inset:0;pointer-events:none;z-index:2147483646";const a=document.createElement("div"),b=document.createElement("div");h.appendChild(a);h.appendChild(b);(document.documentElement||document.body).appendChild(h);}}
const base="position:fixed;width:{r}px;height:{r}px;pointer-events:none;";
h.children[0].style.cssText=base+{s1};
h.children[1].style.cssText=base+{s2};
}})();"#,
        rtl_js = rtl_js,
        r = r,
        s1 = to_json_string(&s1, "\"\""),
        s2 = to_json_string(&s2, "\"\"")
    )
}

pub fn dock_pad_js(enabled: bool, dark: bool) -> String {
    if !enabled {
        return r#"(()=>{const e=document.getElementById("__oniya_dock_pad");if(e)e.remove();})();"#.into();
    }
    let bg = if dark { "#111318" } else { "#eef0f3" };
    format!(
        r#"(()=>{{
const id="__oniya_dock_pad";
let s=document.getElementById(id);
if(!s){{s=document.createElement("style");s.id=id;(document.head||document.documentElement).appendChild(s);}}
s.textContent="html{{position:relative!important;padding-top:76px!important;scroll-padding-top:80px!important;box-sizing:border-box!important}}html::before{{content:''!important;position:absolute!important;top:0!important;left:0!important;right:0!important;height:76px!important;background:{bg}!important;pointer-events:none!important;z-index:0!important}}";
}})();"#,
        bg = bg
    )
}
