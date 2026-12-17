using System;
using System.Drawing;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Diagnostics;
using System.Text;
using System.Security.Cryptography;
using System.Windows.Forms;

[assembly:AssemblyTitle("Лагуна V · Установка и ярлык")]
[assembly:AssemblyProduct("Лагуна")]
[assembly:AssemblyVersion("0.7.0.0")]

internal static class Setup {
    static readonly Assembly App=typeof(Setup).Assembly;
    static readonly string Root=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Programs","Laguna","0.7.0");
    static readonly string Exe=Path.Combine(Root,"Laguna.exe");
#if REPAIR
    static readonly bool Repair=true;
#else
    static readonly bool Repair=false;
#endif
    static string Digest(string path) {
        using(var input=File.OpenRead(path))
        using(var sha=SHA256.Create())return Convert.ToBase64String(sha.ComputeHash(input));
    }
    static void Put(Stream input,string path,string expected) {
        Directory.CreateDirectory(Path.GetDirectoryName(path));
        var part=path+"."+Guid.NewGuid().ToString("N")+".part";
        try {
            using(var output=new FileStream(part,FileMode.CreateNew,FileAccess.Write,FileShare.None))input.CopyTo(output);
            if(Digest(part)!=expected)throw new InvalidDataException("Не прошла проверка файла "+Path.GetFileName(path));
            if(File.Exists(path))File.Replace(part,path,null);
            else File.Move(part,path);
        } finally {if(File.Exists(part))File.Delete(part);}
    }
    // The small repair build contains only the index and icon. It never writes game files.
    static void Files(string root) {
        using(var payload=Repair?null:App.GetManifestResourceStream("payload"))
        using(var zip=Repair?null:new ZipArchive(payload,ZipArchiveMode.Read))
        using(var list=new StreamReader(App.GetManifestResourceStream("index"),Encoding.UTF8)){
            int count=0;
            string line;
            while((line=list.ReadLine())!=null){
                int split=line.IndexOf('\t');
                var digest=line.Substring(0,split);
                var name=line.Substring(split+1);
                var path=Path.GetFullPath(Path.Combine(root,name));
                if(!path.StartsWith(root+Path.DirectorySeparatorChar,StringComparison.OrdinalIgnoreCase))
                    throw new InvalidDataException("Неожиданный путь внутри архива.");
                if(name=="Laguna.exe"||name.StartsWith("data/",StringComparison.Ordinal))count++;
                else if(Repair)continue;
                if(File.Exists(path)&&Digest(path)==digest)continue;
                if(Repair)throw new InvalidDataException("Файл "+name+" отсутствует или отличается от версии 0.7.0.\nСкачайте полный установщик Laguna7-Setup.exe.");
                using(var input=name=="LagunaOcean.ico"?App.GetManifestResourceStream("icon"):zip.GetEntry("Laguna7/"+name).Open())
                    Put(input,path,digest);
            }
            if(count<2 || !File.Exists(Path.Combine(root,"Laguna.exe")))throw new InvalidDataException("Не найдены файлы игры.");
        }
    }
    static string Profile(string root) {
        if(Repair)return "";

        string failed="";
        foreach (var file in new[]{"player.txt","laguna.ini"}) {
            var from=Path.Combine(Path.GetDirectoryName(root),"0.6.0",file);
            if(!File.Exists(from))from=Path.Combine(Path.GetDirectoryName(root),"0.5.3",file);
            if(!File.Exists(from))from=Path.Combine(Path.GetDirectoryName(root),"0.5.2",file);
            if(!File.Exists(from))from=Path.Combine(Path.GetDirectoryName(root),"0.5.1",file);
            if(!File.Exists(from))from=Path.Combine(Path.GetDirectoryName(root),"0.5.0",file);
            var to=Path.Combine(root,file);
            try{if(!File.Exists(to)&&File.Exists(from))File.Copy(from,to,false);}
            catch(Exception){failed+="\nНе удалось перенести "+file+" из предыдущей версии.";}
        }
        return failed;
    }
    static string Folder(Environment.SpecialFolder kind){
        try{return Environment.GetFolderPath(kind);}catch(Exception){return "";}
    }
    internal static string Install(string root,string desktop,string programs,Encoding ansi) {
        Files(root);
        string warning=Profile(root);
        string link=null;
        try{link=ShellLinks.Save(desktop,root,ansi);}catch(Exception){}
        if(link!=null)return "Рабочий стол  ·  "+Path.GetFileNameWithoutExtension(link)+warning;
        try{link=ShellLinks.Save(programs,root,ansi);}catch(Exception){}
        if(link!=null)return "Ярлык доступен в меню «Пуск»  ·  "+Path.GetFileNameWithoutExtension(link)+warning;
        return "Windows не сохранила ярлык. Запустите игру здесь или откройте Laguna.exe в папке игры."+warning;
    }
    static string Run() {
        return Install(Root,Folder(Environment.SpecialFolder.DesktopDirectory),Folder(Environment.SpecialFolder.Programs),Encoding.Default);
    }
    static string Failure(Exception e) {
        int code=e.HResult&65535;
        var action=Repair?"Не удалось проверить установленную игру.":"Не удалось установить файлы игры.";
        if(code==32||code==33)action+=" Закройте программу, которая использует файл.";
        else if(e is UnauthorizedAccessException)action+=" Проверьте доступ к папке игры.";
        else if(code==112)action+=" Освободите место на диске.";
        return action+"\n\n"+e.Message;
    }
    [STAThread]
    static int Main(string[] args) {
        bool quiet=Array.IndexOf(args,"--install-only")>=0;
        try{
            if(quiet){Run();return 0;}
            Application.EnableVisualStyles();
            using(var f=new Form()){
                f.Text=Repair?"Лагуна V · Восстановление ярлыка":"Лагуна V · Установка 0.7.0";
                f.Icon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
                f.ClientSize=new Size(560,333);
                f.FormBorderStyle=FormBorderStyle.FixedDialog;
                f.StartPosition=FormStartPosition.CenterScreen;
                f.MaximizeBox=false;
                f.BackColor=Color.FromArgb(7,31,42);
                f.Font=new Font("Segoe UI",11);
                var title=new Label{Text="Лагуна V",Bounds=new Rectangle(108,20,400,61),Font=new Font("Segoe UI Semibold",27),ForeColor=Color.White};
                f.Controls.Add(title);
                f.Controls.Add(new PictureBox{Image=f.Icon.ToBitmap(),Bounds=new Rectangle(32,22,58,58),SizeMode=PictureBoxSizeMode.Zoom});
                var headline=new Label{Text=Repair?"Восстановление ярлыка игры 0.7.0":"Установка игры 0.7.0 для текущего пользователя",Bounds=new Rectangle(30,99,505,31),ForeColor=Color.White};
                var hint=new Label{Text=Repair?"Проверим файлы игры и добавим ярлык на рабочий стол или в меню «Пуск».":"Если рабочий стол недоступен, ярлык появится в меню «Пуск». Играть можно и без ярлыка.",Bounds=new Rectangle(30,132,505,77),ForeColor=Color.FromArgb(169,206,211)};
                var location=new Label{Text=Root,Bounds=new Rectangle(30,209,505,51),Font=new Font("Segoe UI",9),ForeColor=Color.FromArgb(146,183,193),AutoEllipsis=true};
                var button=new Button{Text=Repair?"Восстановить ярлык":"Установить и играть",Bounds=new Rectangle(32,264,496,45),BackColor=Color.FromArgb(104,230,203),ForeColor=f.BackColor,FlatStyle=FlatStyle.Flat,Font=new Font("Segoe UI Semibold",12)};
                var browse=new Button{Text="Открыть папку",Bounds=new Rectangle(32,264,230,45),BackColor=Color.FromArgb(20,63,76),ForeColor=Color.White,FlatStyle=FlatStyle.Flat,Visible=false};
                f.Controls.AddRange(new Control[]{headline,hint,location,button,browse});
                f.AcceptButton=button;
                browse.Click+=delegate{
                    try{Process.Start(new ProcessStartInfo(Root){UseShellExecute=true});}
                    catch(Exception err){MessageBox.Show(f,"Не удалось открыть папку.\n"+Root+"\n"+err.Message,"Лагуна V");}
                };
                bool ready=false;
                button.Click+=delegate{
                    if(!ready){
                        button.Enabled=false;button.Text="Проверяем файлы…";f.Refresh();
                        string status;
                        try{status=Run();}
                        catch(Exception err){
                            MessageBox.Show(f,Failure(err),"Лагуна V");
                            button.Enabled=true;button.Text="Повторить";return;
                        }
                        ready=true;
                        headline.Text=Repair?"Файлы игры проверены":"Игра установлена";
                        hint.Text=status;
                        button.Bounds=new Rectangle(279,264,249,45);
                        button.Text="Играть";button.Enabled=true;browse.Visible=true;
                        if(Repair||!status.StartsWith("Рабочий стол",StringComparison.Ordinal)||status.Contains("\n"))return;
                    }
                    try{
                        Process.Start(new ProcessStartInfo(Exe){WorkingDirectory=Root,UseShellExecute=false});
                        f.Close();
                    }catch(Exception err){
                        MessageBox.Show(f,"Файлы установлены, но запустить игру не удалось.\n"+err.Message+"\n"+Exe,"Лагуна V");
                    }
                };
                Application.Run(f);
            }
            return 0;
        }catch(Exception err){
            if(!quiet)MessageBox.Show(err.Message,"Лагуна V");
            return 1;
        }
    }
}
