using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Windows.Forms;

[assembly: AssemblyTitle("WhiteLauncher Setup")]
[assembly: AssemblyProduct("WhiteLauncher")]
[assembly: AssemblyCompany("WhiteLauncher")]

static class Setup {
    const string App = "WhiteLauncher";
    const string Exe = App + ".exe";

    static bool Matches(string path, Stream source) {
        if (!File.Exists(path) || new FileInfo(path).Length != source.Length) return false;
        using (var file = File.OpenRead(path))
        using (var hash = System.Security.Cryptography.SHA256.Create()) {
            var a = hash.ComputeHash(file);
            var b = hash.ComputeHash(source);
            source.Position = 0;
            return System.Collections.StructuralComparisons.StructuralEqualityComparer.Equals(a, b);
        }
    }

    static void WriteResource(string dir, string name) {
        string path = Path.Combine(dir, name);
        using (var source = Assembly.GetExecutingAssembly().GetManifestResourceStream(name)) {
            if (source == null) throw new InvalidDataException(name);
            if (Matches(path, source)) return;
            string temp = Path.Combine(dir, Guid.NewGuid().ToString("N") + ".tmp");
            using (var output = new FileStream(temp, FileMode.CreateNew, FileAccess.Write)) {
                source.CopyTo(output);
            }
            try {
                if (File.Exists(path)) File.Replace(temp, path, null);
                else File.Move(temp, path);
            } finally {
                if (File.Exists(temp)) File.Delete(temp);
            }
        }
    }

    static string Install(string dir) {
        Directory.CreateDirectory(dir);
        WriteResource(dir, "LICENSE");
        WriteResource(dir, "NOTICE.txt");
        WriteResource(dir, Exe);
        return Path.Combine(dir, Exe);
    }

    static void StartMenu(string exe) {
        string programs = Environment.GetFolderPath(Environment.SpecialFolder.Programs);
        if (String.IsNullOrEmpty(programs)) return;
        string link = Path.Combine(programs, App + ".lnk");
        if (File.Exists(link)) return;
        dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell"));
        dynamic shortcut = shell.CreateShortcut(link);
        shortcut.TargetPath = exe;
        shortcut.WorkingDirectory = Path.GetDirectoryName(exe);
        shortcut.Save();
    }

    [STAThread]
    static int Main(string[] args) {
        bool verify = args.Length == 1 && args[0] == "--verify";
        try {
            if (verify) {
                string test = Path.Combine(Application.StartupPath, "verify-" + Guid.NewGuid().ToString("N"));
                Install(test);
                Install(test);
                return 0;
            }
            string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            if (String.IsNullOrEmpty(local)) throw new DirectoryNotFoundException("LocalAppData");
            string dir = Path.Combine(local, "Programs", App);
            string exe = Install(dir);
            try { StartMenu(exe); }
            catch (Exception e) { Trace.TraceWarning(e.Message); }
            Process.Start(new ProcessStartInfo(exe) { WorkingDirectory = dir, UseShellExecute = false });
            return 0;
        } catch (Exception e) {
            if (!verify) MessageBox.Show(e.Message, App, MessageBoxButtons.OK, MessageBoxIcon.Error);
            return 1;
        }
    }
}
