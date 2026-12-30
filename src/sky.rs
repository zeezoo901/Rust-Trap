//! Original procedural sky textures for clients with local default sky images.
use image::{ImageFormat, Rgb, RgbImage};
use std::{io::Cursor, path::{Path,PathBuf}};

#[derive(Clone,Copy,PartialEq,Eq)]
pub enum Pack { Sunset, Aurora, Nebula, Midnight }
impl Pack {
    pub const ALL: [Self;4] = [Self::Sunset,Self::Aurora,Self::Nebula,Self::Midnight];
    pub fn name(self) -> &'static str {
        match self { Self::Sunset=>"Golden sunset",Self::Aurora=>"Polar aurora",Self::Nebula=>"Violet nebula",Self::Midnight=>"Midnight stars" }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Sunset=>"Warm amber sunlight",
            Self::Aurora=>"Mint and icy blue light",
            Self::Nebula=>"Violet and magenta tones",
            Self::Midnight=>"Cool blue moonlight",
        }
    }
    fn celestial_colors(self) -> ([u8;3],[u8;3]) {
        match self {
            Self::Sunset=>([255,178,88],[255,209,160]),
            Self::Aurora=>([130,255,205],[151,218,255]),
            Self::Nebula=>([229,145,255],[194,161,255]),
            Self::Midnight=>([157,197,255],[180,208,255]),
        }
    }
}
const FACES: [&str;6] = ["bk","dn","ft","lf","rt","up"];
fn hash(x:i32,y:i32,z:i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ (z as u32).wrapping_mul(0xcb1ab31f);
    h ^= h >> 16; h = h.wrapping_mul(0x7feb352d); h ^= h >> 15; h = h.wrapping_mul(0x846ca68b); h ^ (h >> 16)
}
fn smooth(t:f32) -> f32 { let t=t.clamp(0.,1.); t*t*(3.-2.*t) }
fn lerp(a:f32,b:f32,t:f32) -> f32 { a+(b-a)*t }
fn noise(x:f32,y:f32,z:f32) -> f32 {
    let (ix,iy,iz)=(x.floor() as i32,y.floor() as i32,z.floor() as i32);
    let (u,v,w)=(smooth(x-x.floor()),smooth(y-y.floor()),smooth(z-z.floor()));
    let at=|a:i32,b:i32,c:i32| (hash(ix+a,iy+b,iz+c) as f64/u32::MAX as f64) as f32;
    let plane=|c| lerp(lerp(at(0,0,c),at(1,0,c),u),lerp(at(0,1,c),at(1,1,c),u),v);
    lerp(plane(0),plane(1),w)
}
fn blend(a:[f32;3],b:[f32;3],t:f32) -> [f32;3] {
    let t=t.clamp(0.,1.); [lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t)]
}
fn normalize(v:[f32;3]) -> [f32;3] {
    let d=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt().max(0.0001);
    [v[0]/d,v[1]/d,v[2]/d]
}
fn color(pack:Pack, d:[f32;3]) -> [u8;3] {
    let [x,y,z]=d;
    let horizon=(-y.abs()*7.).exp();
    let cloud=noise(x*5.+4.,y*5.,z*5.)*0.55
        +noise(x*12.,y*12.+8.,z*12.)*0.30+noise(x*28.,y*28.,z*28.+3.)*0.15;
    let mut rgb=match pack {
        Pack::Sunset => {
            let c=blend([0.12,0.10,0.25],[0.95,0.42,0.20],horizon);
            let sun=(x*0.27+y*0.13+z*0.954).clamp(-1.,1.);
            blend(c,[1.,0.83,0.49],((sun-0.93)*14.).clamp(0.,1.).powi(3)*0.8+smooth((sun-0.9985)*900.)*0.2)
        }
        Pack::Aurora => {
            let c=blend([0.015,0.045,0.12],[0.07,0.30,0.32],horizon*0.8);
            let band=(y-(x*5.+z*3.).sin()*0.14-0.22).abs();
            let glow=(-band*13.).exp()*(0.45+cloud*0.65);
            blend(c,[0.20,0.95,0.65],glow)
        }
        Pack::Nebula => {
            let c=blend([0.035,0.025,0.095],[0.24,0.10,0.38],horizon);
            let band=(y+x*0.40-z*0.18).abs();
            blend(c,[0.70,0.23,0.80],(-band*4.).exp()*smooth((cloud-0.30)*2.5))
        }
        Pack::Midnight => blend([0.012,0.025,0.065],[0.12,0.21,0.38],horizon*0.75),
    };
    if pack == Pack::Sunset {
        rgb=blend(rgb,[0.85,0.61,0.54],smooth((cloud-0.52)*3.)*horizon*0.26);
    }
    if pack != Pack::Sunset {
        let q=[x*170.,y*170.,z*170.];
        let cell=[q[0].floor() as i32,q[1].floor() as i32,q[2].floor() as i32];
        let h=hash(cell[0],cell[1],cell[2]);
        if h%100 < 5 && y > -0.22 {
            let dist=((q[0]-cell[0] as f32-0.5).powi(2)+(q[1]-cell[1] as f32-0.5).powi(2)+(q[2]-cell[2] as f32-0.5).powi(2)).sqrt();
            let star=(1.-dist/0.37).clamp(0.,1.).powi(2)*1.7;
            rgb=blend(rgb,[0.85,0.91,1.],star);
        }
    }
    rgb.map(|c| (c.clamp(0.,1.)*255.) as u8)
}
fn direction(face:usize,u:f32,v:f32) -> [f32;3] {
    normalize(match face {
        0=>[u,-v,1.],1=>[u,-1.,-v],2=>[-u,-v,-1.],
        3=>[-1.,-v,u],4=>[1.,-v,-u],_=>[u,1.,v],
    })
}
pub fn preview(pack:Pack) -> ([usize;2],Vec<u8>) {
    let (w,h)=(480usize,240usize);
    let mut rgba=Vec::with_capacity(w*h*4);
    for y in 0..h { for x in 0..w {
        let lon=(x as f32/w as f32-0.5)*std::f32::consts::TAU;
        let lat=(0.5-y as f32/h as f32)*std::f32::consts::PI;
        let c=color(pack,[lat.cos()*lon.sin(),lat.sin(),lat.cos()*lon.cos()]);
        rgba.extend_from_slice(&[c[0],c[1],c[2],255]);
    }}
    ([w,h],rgba)
}
pub fn local_support(root:&Path) -> (bool,bool) {
    let skybox=find_targets(root).is_ok();
    let celestial=["sun.jpg","moon.jpg"].iter().all(|name|root.join("content").join("sky").join(name).is_file());
    (skybox,celestial)
}
pub fn apply_celestial(root:&Path,pack:Pack) -> Result<usize,String> {
    let (sun,moon)=pack.celestial_colors();
    let mut files=Vec::new();
    for (name,tint) in [("sun.jpg",sun),("moon.jpg",moon)] {
        let relative=PathBuf::from("content").join("sky").join(name);
        let original=crate::changes::original(root,&relative)?
            .ok_or_else(||format!("Local {name} was not found."))?;
        let source=image::load_from_memory(&original).map_err(|e|e.to_string())?.to_rgb8();
        let tinted=RgbImage::from_fn(source.width(),source.height(),|x,y| {
            let p=source.get_pixel(x,y).0;
            let lum=(0.2126*p[0] as f32+0.7152*p[1] as f32+0.0722*p[2] as f32)/255.;
            Rgb(tint.map(|c|(c as f32*lum).clamp(0.,255.) as u8))
        });
        let mut bytes=Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes,95)
            .encode_image(&tinted).map_err(|e|e.to_string())?;
        files.push((relative,bytes));
    }
    crate::changes::apply(root,files)
}
fn face_image(pack:Pack, face:usize, size:u32) -> RgbImage {
    RgbImage::from_fn(size,size,|x,y| {
        let u=(x as f32+0.5)*2./size as f32-1.;
        let v=(y as f32+0.5)*2./size as f32-1.;
        Rgb(color(pack,direction(face,u,v)))
    })
}
fn find_targets(root:&Path) -> Result<Vec<PathBuf>,String> {
    for rel in ["content/textures/sky","content/sky","content/textures"] {
        let dir=root.join(rel);
        if !dir.is_dir() { continue; }
        let entries:Vec<_>=std::fs::read_dir(&dir).map_err(|e|e.to_string())?.filter_map(Result::ok).map(|e|e.path()).collect();
        let mut result=Vec::new();
        for face in FACES {
            let stem=format!("sky512_{face}");
            let Some(path)=entries.iter().find(|p| p.file_stem().is_some_and(|s|s.to_string_lossy().eq_ignore_ascii_case(&stem))
                && p.extension().is_some_and(|e|e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"))) else { break; };
            result.push(path.strip_prefix(root).map_err(|e|e.to_string())?.to_owned());
        }
        if result.len()==6 { return Ok(result); }
    }
    Err("This client has no matching local sky512 images. Custom skies in a game may be controlled by the game itself.".into())
}
fn custom_face(folder:&Path,face:&str) -> Option<PathBuf> {
    [format!("{face}.png"),format!("sky512_{face}.png"),format!("{face}.jpg"),format!("sky512_{face}.jpg")]
        .into_iter().map(|s|folder.join(s)).find(|p|p.is_file())
}
pub fn apply(root:&Path, pack:Option<Pack>, custom:&Path) -> Result<usize,String> {
    let targets=find_targets(root)?;
    let mut files=Vec::new();
    for (index,relative) in targets.into_iter().enumerate() {
        let target=root.join(&relative);
        let (w,h)=image::image_dimensions(&target).map_err(|e|format!("Cannot read {}: {e}",relative.display()))?;
        if w != h || !(16..=2048).contains(&w) { return Err("Unsupported local sky dimensions.".into()); }
        let img=if let Some(pack)=pack { face_image(pack,index,w) } else {
            let path=custom_face(custom,FACES[index]).ok_or_else(||format!("Missing {}.png in custom folder.",FACES[index]))?;
            let source=image::open(path).map_err(|e|e.to_string())?;
            if source.width()!=source.height() { return Err("Custom sky faces must be square.".into()); }
            source.resize_exact(w,h,image::imageops::FilterType::Lanczos3).to_rgb8()
        };
        let format=if target.extension().is_some_and(|e|e.eq_ignore_ascii_case("png")) {ImageFormat::Png} else {ImageFormat::Jpeg};
        let mut bytes=Cursor::new(Vec::new());
        image::DynamicImage::ImageRgb8(img).write_to(&mut bytes,format).map_err(|e|e.to_string())?;
        files.push((relative,bytes.into_inner()));
    }
    crate::changes::apply(root,files)
}
pub fn export_dir(pack:Pack) -> PathBuf {
    crate::store::file().parent().unwrap().join("sky-packs").join(pack.name().replace(' ',"-"))
}
pub fn export(pack:Pack) -> Result<usize,String> {
    let dir=export_dir(pack);
    std::fs::create_dir_all(&dir).map_err(|e|e.to_string())?;
    for (index,face) in FACES.iter().enumerate() {
        let path=dir.join(format!("sky512_{face}.png"));
        face_image(pack,index,512).save(&path).map_err(|e|format!("{}: {e}",path.display()))?;
    }
    Ok(6)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_packs_render_and_face_directions_are_unit_length() {
        for pack in Pack::ALL {
            for face in 0..6 {
                let img=face_image(pack,face,8);
                assert_eq!(img.dimensions(),(8,8));
                let d=direction(face,0.,0.);
                assert!((d.iter().map(|v|v*v).sum::<f32>()-1.).abs()<0.001);
            }
        }
    }
    #[test]
    fn celestial_tint_can_be_restored() {
        let root=std::env::temp_dir().join(format!("rusttrap-sky-test-{}",std::process::id()));
        let dir=root.join("content").join("sky");
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["sun.jpg","moon.jpg"] {
            RgbImage::from_pixel(16,16,Rgb([180,180,180])).save(dir.join(name)).unwrap();
        }
        let original=std::fs::read(dir.join("sun.jpg")).unwrap();
        assert_eq!(local_support(&root),(false,true));
        assert_eq!(apply_celestial(&root,Pack::Sunset).unwrap(),2);
        assert_ne!(std::fs::read(dir.join("sun.jpg")).unwrap(),original);
        assert_eq!(crate::changes::restore(&root).unwrap(),2);
        assert_eq!(std::fs::read(dir.join("sun.jpg")).unwrap(),original);
        crate::changes::remove_test_journal(&root);
        std::fs::remove_dir_all(root).unwrap();
    }
}
