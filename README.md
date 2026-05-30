# Fulgur Viewer

基于 [egui](https://github.com/emilk/egui) 的图片查看器。

## 功能

- 图片查看，拖拽平移，滚轮缩放，拖拽文件到窗口打开
- 标题栏显示 `filename - w x h - filesize`
- 支持 PNG、JPEG、GIF（动图）、WebP、BMP、TIFF、ICO、AVIF、SVG
- 系统主题自适应
- 命令行打开：`fulgur.exe image.png`
- 快捷键：`Ctrl+=` 放大 / `Ctrl+-` 缩小 / `Ctrl+0` 重置 / `Ctrl+W` 退出
- 异步加载，大图不卡 UI

## 构建

### 环境要求

- Rust（msvc 工具链）
- vcpkg：`vcpkg install dav1d pkgconf`
- Python：`pip install meson`
- NSIS（打包）

### 编译

```powershell
cargo build --release
```

### 打包

```powershell
makensis installer.nsi
```

