using System;
using System.IO;
using System.Threading.Tasks;
using System.Windows.Forms;
using Microsoft.Web.WebView2.Core;
using Microsoft.Web.WebView2.WinForms;

// Isolated renderer experiment, intentionally not a normal application command.
internal static class WebViewProbe {
    [STAThread]
    private static void Main(string[] args) {
        if (args.Length != 3) throw new ArgumentException("input.html output.pdf isolated-user-data");
        Application.EnableVisualStyles();
        var form = new Form { ShowInTaskbar = false, Opacity = 0, Width = 1000, Height = 800 };
        var view = new WebView2 { Dock = DockStyle.Fill };
        form.Controls.Add(view);
        var timer = new Timer { Interval = 60000 };
        timer.Tick += (s, e) => { Console.Error.WriteLine("WebView2 timeout"); Environment.Exit(2); };
        form.Shown += async (s, e) => {
            try {
                timer.Start();
                var env = await CoreWebView2Environment.CreateAsync(null, Path.GetFullPath(args[2]),
                    new CoreWebView2EnvironmentOptions("--disable-background-networking --disable-component-update"));
                await view.EnsureCoreWebView2Async(env);
                view.CoreWebView2.AddWebResourceRequestedFilter("*", CoreWebView2WebResourceContext.All);
                view.CoreWebView2.WebResourceRequested += (sender, request) => {
                    var uri = new Uri(request.Request.Uri);
                    if (uri.Scheme != "file" && uri.Scheme != "data")
                        request.Response = env.CreateWebResourceResponse(new MemoryStream(), 403, "Offline probe", "");
                };
                var ready = new TaskCompletionSource<bool>();
                view.CoreWebView2.NavigationCompleted += (sender, ev) => {
                    if (ev.IsSuccess) ready.TrySetResult(true);
                    else ready.TrySetException(new Exception("Navigation: " + ev.WebErrorStatus));
                };
                view.Source = new Uri(Path.GetFullPath(args[0]));
                await ready.Task;
                await view.CoreWebView2.ExecuteScriptAsync("document.fonts.ready.then(()=>window.docFontsReady=true)");
                for (var i = 0; i < 100; i++) {
                    if (await view.CoreWebView2.ExecuteScriptAsync("window.docFontsReady===true") == "true") break;
                    if (i == 99) throw new Exception("Fonts not ready");
                    await Task.Delay(50);
                }
                var settings = env.CreatePrintSettings();
                settings.ShouldPrintBackgrounds = false;
                settings.ShouldPrintHeaderAndFooter = false;
                settings.MarginTop = 0; settings.MarginBottom = 0;
                settings.MarginLeft = 0; settings.MarginRight = 0;
                settings.PageWidth = 210.0 / 25.4; settings.PageHeight = 297.0 / 25.4;
                if (!await view.CoreWebView2.PrintToPdfAsync(Path.GetFullPath(args[1]), settings))
                    throw new Exception("PrintToPdf returned false");
                File.WriteAllText(args[1] + ".runtime.txt", env.BrowserVersionString + "\n");
                timer.Stop(); form.Close();
            } catch (Exception error) { Console.Error.WriteLine(error); Environment.Exit(1); }
        };
        Application.Run(form);
    }
}
