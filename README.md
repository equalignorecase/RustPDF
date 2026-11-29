# RustPDF

แอปพลิเคชันเปิดอ่านและแก้ไขไฟล์ PDF บนเดสก์ท็อปที่ทำงานแบบออฟไลน์ 100% พัฒนาด้วย **Rust** และ **Dioxus** ในสไตล์ Modern Minimal รองรับทั้ง **macOS** และ **Windows**

## ฟีเจอร์หลัก

- **ดีไซน์ Modern Minimal**: แถบเครื่องมือแถวเดียวสไตล์ macOS ใช้ไอคอน SVG เส้นบางคมชัด
- **รองรับ Light / Dark Mode**: สลับโหมดสว่างและโหมดมืดได้จากแถบเครื่องมือ พร้อมบันทึกค่าอัตโนมัติ
- **รองรับ 2 ภาษา (EN / ไทย)**: ค่าเริ่มต้นเป็นภาษาอังกฤษ สามารถสลับเป็นภาษาไทยได้ทันทีและจำค่าข้ามเซสชัน
- **เลื่อนอ่านต่อเนื่องและย่อ/ขยาย**: รองรับการเลื่อนอ่านทุกหน้าต่อเนื่อง พร้อมปุ่มย่อ/ขยาย `- / 100% / +` (`50%–200%`)
- **แก้ไขไฟล์ PDF ในตัว (Edit Mode)**:
  - **จัดการหน้ากระดาษ**: ลบหน้า, เลื่อนหน้าขึ้น/ลง (สลับลำดับ), บันทึกการหมุน 90° ลงไฟล์จริง, รวมไฟล์ PDF (`Merge`) และแยกหน้า (`Extract`)
  - **พิมพ์ข้อความบนกระดาษโดยตรง (Text Box)**: คลิกบนหน้า PDF แล้วพิมพ์ได้ทันที รองรับหลายบรรทัด ภาษาไทย/อังกฤษ เลือกฟอนต์ `.ttf` ในเครื่อง และกำหนดขนาดฟอนต์เองได้ (`6–144 pt`)
  - **ไฮไลต์และวางรูป/ลายเซ็น**: วาง Highlight สีโปร่งแสง และวางรูปภาพ/ลายเซ็น (`PNG`/`JPG`)
  - **ลากย้ายด้วยเมาส์ (Drag & Drop)**: กดลากเพื่อย้ายตำแหน่ง Text, Highlight และ Image บนหน้ากระดาษได้ทันที
  - **บันทึกปลอดภัย**: แยกปุ่ม **Save As** (ไฟล์ใหม่) และ **Save** (ทับไฟล์เดิมแบบปลอดภัยทั้งบน macOS และ Windows)
- **บุ๊กมาร์ก, หมุดตำแหน่ง และไฟล์ล่าสุด**: บันทึกหน้าอ่านค้าง ปักหมุดตำแหน่งเฉพาะจุด และประวัติไฟล์ล่าสุดสูงสุด 10 ไฟล์
- **ออฟไลน์ 100%**: ไม่มีการส่งข้อมูลออกเน็ตเวิร์ก ไม่มี Telemetry และไม่มีระบบ AI

## ดาวน์โหลดตัวติดตั้งสำเร็จรูป (macOS & Windows)

ดาวน์โหลดตัวติดตั้งล่าสุดได้จากหน้า [GitHub Releases](https://github.com/equalignorecase/RustPDF/releases):

- **macOS (Apple Silicon)**: `RustPDF-v*-macos-arm64.dmg`
- **macOS (Intel)**: `RustPDF-v*-macos-x64.dmg`
- **Windows (Installer)**: `RustPDF-v*-windows-x64-setup.exe`
- **Windows (Portable)**: `RustPDF-v*-windows-x64-portable.zip`

## วิธีติดตั้งและรันจากซอร์สโค้ด

### สิ่งที่ต้องมี

- Rust และ Cargo (`https://rustup.rs/`)
- ไลบรารี PDFium (`libpdfium.dylib` บน macOS หรือ `pdfium.dll` บน Windows)

### macOS (Apple Silicon / ARM64)

```bash
git clone https://github.com/equalignorecase/RustPDF.git
cd RustPDF

mkdir -p lib
curl -L -o pdfium-mac-arm64.tgz \
  "https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-mac-arm64.tgz" && \
  tar -xzf pdfium-mac-arm64.tgz -C lib --strip-components=1 && \
  rm pdfium-mac-arm64.tgz

cargo run --release
```

สำหรับ Mac ชิป Intel (`x64`) ให้ดาวน์โหลดไฟล์ `pdfium-mac-x64.tgz` แทน

### Windows (x64 — PowerShell)

```powershell
git clone https://github.com/equalignorecase/RustPDF.git
cd RustPDF

New-Item -ItemType Directory -Force -Path lib | Out-Null
Invoke-WebRequest -Uri "https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz" -OutFile pdfium-win-x64.tgz
tar -xzf pdfium-win-x64.tgz -C lib
Copy-Item lib\bin\pdfium.dll lib\pdfium.dll -Force
Remove-Item pdfium-win-x64.tgz -Force

cargo run --release
```

สำหรับการแจกจ่ายบน Windows สามารถนำ `target\release\rustpdf.exe` และ `lib\pdfium.dll` วางไว้ในโฟลเดอร์เดียวกันแล้วดับเบิลคลิกเปิดได้เลย (หรือดาวน์โหลดไฟล์ Build อัตโนมัติได้จากแท็บ **Actions** บน GitHub)

### รันการทดสอบ

```bash
cargo test
```

## ที่เก็บไฟล์ตั้งค่าและข้อมูล

- **macOS**: `~/Library/Application Support/rustpdf/`
- **Windows**: `%APPDATA%\rustpdf\`
- **Linux**: `~/.config/rustpdf/`

## อ้างอิงและลิขสิทธิ์ต้นฉบับ (Attribution & License)

โปรเจกต์ **RustPDF** ต่อยอดและดัดแปลงมาจากโปรเจกต์ต้นฉบับ:

- **ต้นฉบับ**: [lailogue/rust-pdf-viewer](https://github.com/lailogue/rust-pdf-viewer)
- **ลิขสิทธิ์ต้นฉบับ**: สงวนลิขสิทธิ์และเครดิตแก่ผู้พัฒนาต้นฉบับ (`lailogue/rust-pdf-viewer`) โดยปฏิบัติตามเงื่อนไขลิขสิทธิ์ของโปรเจกต์ต้นฉบับ
