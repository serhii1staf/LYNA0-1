using System;
using System.IO;
using System.Text;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;

// Use the wide Windows Shell interface for every path, including redirected profiles.
[ComImport, Guid("00021401-0000-0000-C000-000000000046")]
internal class ShellLinkObject {}

[ComImport, Guid("000214F9-0000-0000-C000-000000000046"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
internal interface IShellLinkW {
    void GetPath([Out,MarshalAs(UnmanagedType.LPWStr)]StringBuilder path, int size, IntPtr findData, uint flags);
    void GetIDList(out IntPtr pidl);
    void SetIDList(IntPtr pidl);
    void GetDescription([Out,MarshalAs(UnmanagedType.LPWStr)]StringBuilder text,int size);
    void SetDescription([MarshalAs(UnmanagedType.LPWStr)]string text);
    void GetWorkingDirectory([Out,MarshalAs(UnmanagedType.LPWStr)]StringBuilder path,int size);
    void SetWorkingDirectory([MarshalAs(UnmanagedType.LPWStr)]string path);
    void GetArguments([Out,MarshalAs(UnmanagedType.LPWStr)]StringBuilder args,int size);
    void SetArguments([MarshalAs(UnmanagedType.LPWStr)]string args);
    void GetHotkey(out short key);
    void SetHotkey(short key);
    void GetShowCmd(out int cmd);
    void SetShowCmd(int cmd);
    void GetIconLocation([Out,MarshalAs(UnmanagedType.LPWStr)]StringBuilder path,int size,out int icon);
    void SetIconLocation([MarshalAs(UnmanagedType.LPWStr)]string path,int icon);
    void SetRelativePath([MarshalAs(UnmanagedType.LPWStr)]string path,uint reserved);
    void Resolve(IntPtr owner,uint flags);
    void SetPath([MarshalAs(UnmanagedType.LPWStr)]string path);
}

internal static class ShellLinks {
    internal const string Latin = "Laguna V.lnk";
    internal const string Russian = "Лагуна V.lnk";
    static bool Same(string a,string b) {return String.Equals(a,b,StringComparison.OrdinalIgnoreCase);}

    static string ReadTarget(string path) {
        var obj=new ShellLinkObject();
        try {
            ((IPersistFile)obj).Load(path,0);
            var link=(IShellLinkW)obj;
            var text=new StringBuilder(32768);
            link.GetArguments(text,text.Capacity);
            if(text.Length!=0)return "";
            link.GetPath(text,text.Capacity,IntPtr.Zero,0);
            return text.ToString();
        } finally {Marshal.FinalReleaseComObject(obj);}
    }
    static void Write(string path,string root,string exe) {
        var obj=new ShellLinkObject();
        try {
            var link=(IShellLinkW)obj;
            link.SetPath(exe);
            link.SetWorkingDirectory(root);
            string icon=Path.Combine(root,"LagunaOcean.ico");
            link.SetIconLocation(File.Exists(icon)?icon:exe,0);
            link.SetDescription("Лагуна V · 0.7.0 · Солара");
            link.SetShowCmd(1);
            ((IPersistFile)obj).Save(path,true);
        } finally {Marshal.FinalReleaseComObject(obj);}
    }

    // The encoding is used only to choose a display name. All actual I/O is Unicode.
    internal static string Save(string folder,string root,Encoding ansi) {
        if(String.IsNullOrEmpty(folder)||!Path.IsPathRooted(folder)||!Directory.Exists(folder))return null;
        var exe=Path.Combine(root,"Laguna.exe");
        var old=Path.Combine(Path.GetDirectoryName(root),"0.5.0","Laguna.exe");
        var names=Same(ansi.GetString(ansi.GetBytes(Russian)),Russian)
            ? new[]{Russian,Latin} : new[]{Latin,Russian};
        // Reuse a known game shortcut first. Never overwrite an unrelated or unreadable one.
        foreach(bool replace in new[]{true,false}) foreach(var name in names) {
            string tmp=null;
            try {
                var path=Path.Combine(folder,name);
                if (File.Exists(path)!=replace)continue;
                if(replace) {
                    if((File.GetAttributes(path)&FileAttributes.ReparsePoint)!=0)continue;
                    var target=ReadTarget(path);
                    bool known=Same(target,exe)||Same(target,old);
                    foreach(var v in new[]{"0.5.1","0.5.2","0.5.3","0.6.0"})known|=Same(target,Path.Combine(Path.GetDirectoryName(root),v,"Laguna.exe"));
                    if(!known)continue;
                }
                tmp=Path.Combine(folder,"Laguna-"+Guid.NewGuid().ToString("N")+".lnk");
                Write(tmp,root,exe);
                if(!Same(ReadTarget(tmp),exe))continue;
                if(replace)File.Replace(tmp,path,null);
                else File.Move(tmp,path);
                return path;
            } catch(Exception) {
                // An inaccessible desktop, damaged link or disabled Shell must not abort setup.
            } finally {
                if(tmp!=null)try{File.Delete(tmp);}catch(Exception){}
            }
        }
        return null;
    }
}
