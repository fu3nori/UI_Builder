# src/icon.png -> src/icon.ico (multi-size), src/icon_256.png, installer/welcome.bmp
# Usage: powershell -ExecutionPolicy Bypass -File tools\make_icon.ps1
$ErrorActionPreference = 'Stop'
Add-Type -ReferencedAssemblies System.Drawing @'
using System; using System.Collections.Generic; using System.Drawing; using System.Drawing.Imaging;
using System.IO; using System.Runtime.InteropServices;
public static class IconMaker {
    // Alpha at or below this is leftover noise in the transparent background.
    const int Noise = 16;
    static byte[] q; static int w, h;

    // Area average with premultiplied alpha, so hidden background colours never bleed in.
    static byte[] Scale(double ox, double oy, double side, int n) {
        var o = new byte[n * n * 4]; double k = side / n;
        for (int y = 0; y < n; y++) for (int x = 0; x < n; x++) {
            double l = ox + x * k, r = l + k, t = oy + y * k, b = t + k, a = 0; var c = new double[3];
            for (int sy = Math.Max(0, (int)Math.Floor(t)); sy < Math.Min(h, b); sy++)
            for (int sx = Math.Max(0, (int)Math.Floor(l)); sx < Math.Min(w, r); sx++) {
                int i = (sy * w + sx) * 4; if (q[i + 3] <= Noise) continue;
                double f = (Math.Min(r, sx + 1) - Math.Max(l, sx)) * (Math.Min(b, sy + 1) - Math.Max(t, sy)) * q[i + 3];
                a += f; for (int j = 0; j < 3; j++) c[j] += f * q[i + j];
            }
            int d = (y * n + x) * 4;
            if (a > 0) for (int j = 0; j < 3; j++) o[d + j] = (byte)Math.Round(c[j] / a);
            o[d + 3] = (byte)Math.Min(255, Math.Round(a / (k * k)));
        }
        return o;
    }
    static byte[] Png(byte[] p, int n) {
        using (var b = new Bitmap(n, n, PixelFormat.Format32bppArgb)) using (var m = new MemoryStream()) {
            var d = b.LockBits(new Rectangle(0, 0, n, n), ImageLockMode.WriteOnly, PixelFormat.Format32bppArgb);
            Marshal.Copy(p, 0, d.Scan0, p.Length); b.UnlockBits(d); b.Save(m, ImageFormat.Png); return m.ToArray();
        }
    }
    static byte[] Dib(byte[] p, int n) {
        var m = new MemoryStream(); var o = new BinaryWriter(m); int stride = (n + 31) / 32 * 4;
        o.Write(40); o.Write(n); o.Write(n * 2); o.Write((short)1); o.Write((short)32); o.Write(0);
        o.Write(n * n * 4 + stride * n); o.Write(0); o.Write(0); o.Write(0); o.Write(0);
        for (int y = n - 1; y >= 0; y--) o.Write(p, y * n * 4, n * 4);
        for (int y = n - 1; y >= 0; y--) {
            var row = new byte[stride];
            for (int x = 0; x < n; x++) if (p[(y * n + x) * 4 + 3] == 0) row[x / 8] |= (byte)(0x80 >> (x % 8));
            o.Write(row);
        }
        return m.ToArray();
    }
    // Left-hand picture of the installer's welcome page (24-bit BMP, 2x of 164x314).
    public static void Welcome(string png, string bmp) {
        using (var icon = new Bitmap(png)) using (var b = new Bitmap(328, 628, PixelFormat.Format24bppRgb))
        using (var g = Graphics.FromImage(b)) {
            var all = new Rectangle(0, 0, b.Width, b.Height);
            using (var br = new System.Drawing.Drawing2D.LinearGradientBrush(all, Color.FromArgb(219, 234, 254), Color.FromArgb(96, 150, 245), 90f))
                g.FillRectangle(br, all);
            g.InterpolationMode = System.Drawing.Drawing2D.InterpolationMode.HighQualityBicubic;
            g.DrawImage(icon, 24, 174, 280, 280);
            b.Save(bmp, ImageFormat.Bmp);
        }
    }
    public static void Run(string src, string ico, string png) {
        using (var b = new Bitmap(src)) {
            w = b.Width; h = b.Height; q = new byte[w * h * 4];
            var d = b.LockBits(new Rectangle(0, 0, w, h), ImageLockMode.ReadOnly, PixelFormat.Format32bppArgb);
            Marshal.Copy(d.Scan0, q, 0, q.Length); b.UnlockBits(d);
        }
        int x0 = w, y0 = h, x1 = 0, y1 = 0;
        for (int y = 0; y < h; y++) for (int x = 0; x < w; x++) if (q[(y * w + x) * 4 + 3] > Noise) {
            x0 = Math.Min(x0, x); y0 = Math.Min(y0, y); x1 = Math.Max(x1, x + 1); y1 = Math.Max(y1, y + 1);
        }
        int[] sizes = { 16, 20, 24, 32, 40, 48, 64, 128, 256 }; var data = new List<byte[]>();
        foreach (int n in sizes) {
            // Small sizes use the full frame; larger ones keep a thin margin.
            double side = Math.Max(x1 - x0, y1 - y0) * (n <= 32 ? 1.0 : 1.04);
            var p = Scale((x0 + x1 - side) / 2, (y0 + y1 - side) / 2, side, n);
            if (n == 256) File.WriteAllBytes(png, Png(p, n));
            data.Add(n == 256 ? Png(p, n) : Dib(p, n));
        }
        using (var o = new BinaryWriter(File.Create(ico))) {
            o.Write((short)0); o.Write((short)1); o.Write((short)sizes.Length); int at = 6 + 16 * sizes.Length;
            for (int i = 0; i < sizes.Length; i++) {
                o.Write((byte)sizes[i]); o.Write((byte)sizes[i]); o.Write((short)0); o.Write((short)1); o.Write((short)32);
                o.Write(data[i].Length); o.Write(at); at += data[i].Length;
            }
            foreach (var x in data) o.Write(x);
        }
    }
}
'@
$src = Join-Path (Split-Path $PSScriptRoot) 'src'
[IconMaker]::Run("$src\icon.png", "$src\icon.ico", "$src\icon_256.png")
[IconMaker]::Welcome("$src\icon_256.png", (Join-Path (Split-Path $PSScriptRoot) 'installer\welcome.bmp'))
Get-Item "$src\icon.ico", "$src\icon_256.png" | Select-Object Name, Length
