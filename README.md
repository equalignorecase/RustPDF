# RustPDF

แอปพลิเคชันเปิดอ่านไฟล์ PDF บนเดสก์ท็อปที่ทำงานแบบออฟไลน์ 100% พัฒนาด้วย **Rust** และ **Dioxus** ในสไตล์ Modern Minimal

## ฟีเจอร์หลัก

- **ดีไซน์ Modern Minimal**: แถบเครื่องมือแถวเดียวสไตล์ macOS ใช้ไอคอน SVG เส้นบางคมชัด
- **รองรับ Light / Dark Mode**: สลับโหมดสว่างและโหมดมืดได้จากแถบเครื่องมือ พร้อมบันทึกค่าอัตโนมัติ
- **รองรับ 2 ภาษา (EN / ไทย)**: ค่าเริ่มต้นเป็นภาษาอังกฤษ สามารถสลับเป็นภาษาไทยได้ทันทีและจำค่าข้ามเซสชัน
- **เลื่อนอ่านต่อเนื่องและย่อ/ขยาย**: รองรับการเลื่อนอ่านทุกหน้าต่อเนื่อง พร้อมปุ่มย่อ/ขยาย `- / 100% / +` (`50%–200%`)
- **บุ๊กมาร์ก (Bookmarks)**: บันทึกหน้าอ่านค้างไว้และกระโดดกลับไปยังหน้านั้นได้ทันที
- **หมุดตำแหน่ง (Position Markers)**: ปักหมุดตำแหน่งเฉพาะจุดบนหน้า PDF และคลิกเพื่อเลื่อนไปยังหน้านั้นได้
- **หมุนหน้ากระดาษ (Page Rotation)**: หมุนทีละหน้าหรือหมุนทุกหน้า 90° ตามเข็มนาฬิกาพร้อมจดจำสถานะ
- **ไฟล์ล่าสุด (Recent Files)**: เปิดไฟล์ที่เคยใช้งานล่าสุดได้อย่างรวดเร็ว (สูงสุด 10 ไฟล์)
- **ออฟไลน์ 100%**: ไม่มีการส่งข้อมูลออกเน็ตเวิร์ก ไม่มี Telemetry และไม่มีระบบ AI

## เทคโนโลยีที่ใช้

- **Dioxus 0.5** (`dioxus-desktop`) — เฟรมเวิร์ก UI แบบ Reactive สำหรับเดสก์ท็อป
- **pdfium-render** — เรนเดอร์หน้า PDF คุณภาพสูงผ่าน PDFium
- **rfd** — หน้าต่างเลือกไฟล์แบบ Native ของระบบปฏิบัติการ
- **Tokio** & **Futures** — เรนเดอร์หน้า PDF แบบขนานเพื่อความลื่นไหล

## วิธีติดตั้งและใช้งาน

### สิ่งที่ต้องมี

- Rust และ Cargo (`https://rustup.rs/`)
- ไลบรารี PDFium วางไว้ในโฟลเดอร์ `lib/`

### macOS (Apple Silicon / ARM64)

```bash
git clone https://github.com/equalignorecase/RustPDF.git
cd RustPDF

mkdir -p lib
curl -L -o pdfium-mac-arm64.tgz \
  "https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-mac-arm64.tgz" && \
  tar -xzf pdfium-mac-arm64.tgz -C lib --strip-components=1 && \
  rm pdfium-mac-arm64.tgz

cargo run
```

สำหรับ Mac ชิป Intel (`x64`) ให้ดาวน์โหลดไฟล์ `pdfium-mac-x64.tgz` แทน

### เปิดไฟล์ PDF ผ่าน Command Line

```bash
cargo run -- /path/to/document.pdf
```

### รันการทดสอบ

```bash
cargo test
```

## ที่เก็บไฟล์ตั้งค่าและข้อมูล

การตั้งค่าภาษา ธีม บุ๊กมาร์ก หมุดตำแหน่ง การหมุนหน้า และประวัติไฟล์ล่าสุด จะถูกบันทึกไว้ในเครื่องที่:

- **macOS**: `~/Library/Application Support/rustpdf/`
- **Linux**: `~/.config/rustpdf/`
- **Windows**: `%APPDATA%\rustpdf\`

## อ้างอิงและลิขสิทธิ์ต้นฉบับ (Attribution & License)

โปรเจกต์ **RustPDF** ต่อยอดและดัดแปลงมาจากโปรเจกต์ต้นฉบับ:

- **ต้นฉบับ**: [lailogue/rust-pdf-viewer](https://github.com/lailogue/rust-pdf-viewer)
- **ลิขสิทธิ์ต้นฉบับ**: สงวนลิขสิทธิ์และเครดิตแก่ผู้พัฒนาต้นฉบับ (`lailogue/rust-pdf-viewer`) โดยปฏิบัติตามเงื่อนไขลิขสิทธิ์ของโปรเจกต์ต้นฉบับ
