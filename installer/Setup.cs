using System;
using System.Drawing;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Diagnostics;
using System.Windows.Forms;
[assembly:AssemblyTitle("Лагуна V · Установка")]
[assembly:AssemblyProduct("Лагуна")]
[assembly:AssemblyVersion("0.5.1.0")]

internal static class Setup {
    static readonly string Root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","Laguna","0.5.1");
    static readonly string Exe=Path.Combine(Root,"Laguna.exe");
    static readonly string Ico=Path.Combine(Root,"LagunaOcean.ico");
    static readonly string Link=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory),"Лагуна V.lnk");
    static void Install() {
        var app=Assembly.GetExecutingAssembly();
        Directory.CreateDirectory(Root);
        using(var stream=app.GetManifestResourceStream("payload"))
        using(var zip=new ZipArchive(stream,ZipArchiveMode.Read)){
            foreach(var file in zip.Entries) {
                if(!file.FullName.StartsWith("Laguna51/",StringComparison.Ordinal)) throw new InvalidDataException();
                var path=Path.GetFullPath(Path.Combine(Root,file.FullName.Substring("Laguna51/".Length)));
                if(!path.StartsWith(Root+Path.DirectorySeparatorChar,StringComparison.OrdinalIgnoreCase))throw new InvalidDataException();
                Directory.CreateDirectory(Path.GetDirectoryName(path));
                using(var input=file.Open())
                using(var output=new FileStream(path,FileMode.Create,FileAccess.Write,FileShare.None)) input.CopyTo(output);
            }
        }
        using(var stream=app.GetManifestResourceStream("icon"))
        using(var output=File.Create(Ico))stream.CopyTo(output);
        var previous=Path.Combine(Path.GetDirectoryName(Root),"0.5.0");
        foreach (var file in new[]{"player.txt","laguna.ini"}) {
            var source=Path.Combine(previous,file);
            var dest=Path.Combine(Root,file);
            if(!File.Exists(dest) && File.Exists(source)) File.Copy(source,dest,false);
        }
        dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
        dynamic shortcut=shell.CreateShortcut(Link);
        if(File.Exists(Link)&&!String.Equals((string)shortcut.TargetPath,Exe,StringComparison.OrdinalIgnoreCase)
            &&!String.Equals((string)shortcut.TargetPath,Path.Combine(previous,"Laguna.exe"),StringComparison.OrdinalIgnoreCase))throw new IOException("Уже есть другой ярлык «Лагуна V».");
        shortcut.TargetPath=Exe;
        shortcut.WorkingDirectory=Root;
        shortcut.IconLocation=Ico+",0";
        shortcut.Description="Лагуна V · 0.5.1 · Свободная палуба";
        shortcut.Save();
    }
    [STAThread]
    static int Main(string[] args){
        Application.EnableVisualStyles();
        bool quiet=Array.IndexOf(args,"--install-only")>=0;
        try{
            if(quiet){Install();return 0;}
            using(var f=new Form()){
                f.Text="Лагуна V · 0.5.1";
                f.Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
                f.ClientSize=new Size(552,297);
                f.FormBorderStyle=FormBorderStyle.FixedDialog;
                f.StartPosition=FormStartPosition.CenterScreen;
                f.MaximizeBox=false;
                f.BackColor=Color.FromArgb(7,31,42);
                f.Font=new Font("Segoe UI",11);
                var title=new Label{Text="Лагуна V",Bounds=new Rectangle(111,23,370,57),Font=new Font("Segoe UI Semibold",27),ForeColor=Color.White};
                f.Controls.Add(title);
                f.Controls.Add(new PictureBox{Image=f.Icon.ToBitmap(),Bounds=new Rectangle(34,24,58,58),SizeMode=PictureBoxSizeMode.Zoom});
                f.Controls.Add(new Label{Text="Установить для текущего пользователя Windows".ToString(),Bounds=new Rectangle(32,103,508,30),ForeColor=Color.White});
                var hint=new Label{Text="На рабочем столе появится ярлык «Лагуна V».",Bounds=new Rectangle(32,134,495,31),ForeColor=Color.FromArgb(169,206,211)};
                f.Controls.Add(hint);
                f.Controls.Add(new Label{Text=Root,Bounds=new Rectangle(32,168,490,40),Font=new Font("Segoe UI",9),ForeColor=Color.FromArgb(146,183,193)});
                var button=new Button{Text="Установить и играть",Bounds=new Rectangle(33,219,484,49),BackColor=Color.FromArgb(104,230,203),ForeColor=f.BackColor,FlatStyle=FlatStyle.Flat,Font=new Font("Segoe UI Semibold",12)};
                f.Controls.Add(button);f.AcceptButton=button;
                button.Click+=delegate{
                    button.Enabled=false;button.Text="Установка…";f.Refresh();
                    try{
                        Install();
                        Process.Start(new ProcessStartInfo(Exe){WorkingDirectory=Root});
                        f.Close();
                    }catch(Exception e){
                        MessageBox.Show("Закройте игру и повторите установку.\n"+e.Message,"Лагуна V");
                        button.Enabled=true;button.Text="Повторить";
                    }
                };
                Application.Run(f);
            }
            return 0;
        }catch(Exception e){
            if(!quiet)MessageBox.Show(e.Message,"Лагуна V");
            return 1;
        }
    }
}
