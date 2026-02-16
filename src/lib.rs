use std::io;

use io::BufWriter;
use io::Write;

use io::BufRead;
use io::Cursor;
use io::Read;
use io::Seek;

use exif::Exif;
use exif::Field;
use exif::Reader;
use exif::Tag;

#[derive(serde::Serialize)]
#[non_exhaustive]
pub enum ExifCtx {
    Unspecified,
    Tiff,
    Exif,
    Gps,
    Interop,
}

impl From<exif::Context> for ExifCtx {
    fn from(ctx: exif::Context) -> Self {
        match ctx {
            exif::Context::Tiff => Self::Tiff,
            exif::Context::Exif => Self::Exif,
            exif::Context::Gps => Self::Gps,
            exif::Context::Interop => Self::Interop,
            _ => Self::Unspecified,
        }
    }
}

#[derive(serde::Serialize)]
pub struct ExifTag {
    pub ctx: ExifCtx,
    pub eno: u16,
}

impl From<Tag> for ExifTag {
    fn from(tag: Tag) -> Self {
        Self {
            ctx: tag.0.into(),
            eno: tag.1,
        }
    }
}

#[derive(serde::Serialize)]
pub struct ExifField {
    pub tag: String,
    pub val: String,
}

impl From<&Field> for ExifField {
    fn from(field: &Field) -> Self {
        Self {
            tag: format!("{}", field.tag),
            val: field.display_value().to_string(),
        }
    }
}

pub fn exif2writer<W>(ex: &Exif, mut wtr: W) -> Result<(), io::Error>
where
    W: Write,
{
    let fields = ex.fields();
    for field in fields {
        let ef: ExifField = field.into();
        serde_json::to_writer(&mut wtr, &ef)?;
        writeln!(&mut wtr)?;
    }
    wtr.flush()
}

pub fn exif2stdout(ex: &Exif) -> Result<(), io::Error> {
    let o = io::stdout();
    let mut ol = o.lock();
    exif2writer(ex, BufWriter::new(&mut ol))?;
    ol.flush()
}

pub fn exif_bytes2exif(rdr: &Reader, dat: Vec<u8>) -> Result<Exif, io::Error> {
    rdr.read_raw(dat).map_err(io::Error::other)
}

pub fn exif_container2exif<C>(rdr: &Reader, container: &mut C) -> Result<Option<Exif>, io::Error>
where
    C: BufRead + Seek,
{
    match rdr.read_from_container(container) {
        Ok(ex) => Ok(Some(ex)),
        Err(e) => match e {
            exif::Error::NotFound(_) => Ok(None),
            _ => Err(io::Error::other(e)),
        },
    }
}

pub fn img_bytes2exif(rdr: &Reader, img: &[u8]) -> Result<Option<Exif>, io::Error> {
    let mut cursor = Cursor::new(img);
    exif_container2exif(rdr, &mut cursor)
}

pub fn reader2exif<R>(max_input_bytes: u64, rdr: R) -> Result<Option<Exif>, io::Error>
where
    R: BufRead,
{
    let mut taken = rdr.take(max_input_bytes);
    let mut buf: Vec<u8> = vec![];
    taken.read_to_end(&mut buf)?;
    let erdr = Reader::new();
    img_bytes2exif(&erdr, &buf)
}

pub fn stdin2exif(max_input_bytes: u64) -> Result<Option<Exif>, io::Error> {
    reader2exif(max_input_bytes, io::stdin().lock())
}

pub const MAX_INPUT_BYTES_DEFAULT: u64 = 16777216;

pub fn stdin2exif2json2stdout(max_input_bytes: u64) -> Result<(), io::Error> {
    let oex: Option<Exif> = stdin2exif(max_input_bytes)?;
    match oex {
        None => Ok(()),
        Some(ex) => exif2stdout(&ex),
    }
}
