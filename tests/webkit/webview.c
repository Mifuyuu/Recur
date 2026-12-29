// usage: webview file.html W H [script-file]   prints the script's string result, or stays open
// With SNAP=file.png it also writes what is seen; with TIME=ms every animation is stopped that long after its start.
#include <gtk/gtk.h>
#include <webkit2/webkit2.h>
static const char *script; static GMainLoop *loop;
static void seen(GObject *o, GAsyncResult *r, gpointer u){ GError*e=NULL; cairo_surface_t*s=webkit_web_view_get_snapshot_finish(WEBKIT_WEB_VIEW(o),r,&e); if(!s){fprintf(stderr,"%s\n",e->message);exit(1);} cairo_surface_write_to_png(s,getenv("SNAP")); exit(0);}
static gboolean look(gpointer w){ webkit_web_view_get_snapshot(w,WEBKIT_SNAPSHOT_REGION_VISIBLE,WEBKIT_SNAPSHOT_OPTIONS_NONE,NULL,seen,NULL); return FALSE; }
static void done(GObject *o, GAsyncResult *r, gpointer u){ GError*e=NULL; JSCValue*v=webkit_web_view_evaluate_javascript_finish(WEBKIT_WEB_VIEW(o),r,&e); if(!v){fprintf(stderr,"%s\n",e->message);exit(1);} puts(jsc_value_to_string(v)); fflush(stdout); if(getenv("SNAP")){g_timeout_add(200,look,o);return;} exit(0);}
static gboolean run(gpointer w){ webkit_web_view_evaluate_javascript(w,script,-1,NULL,NULL,NULL,done,NULL); return FALSE; }
static gboolean stop(gpointer w){ if(getenv("TIME")){ char*s=g_strdup_printf("document.getAnimations().forEach(a=>{a.pause();a.currentTime=%s});",getenv("TIME")); webkit_web_view_evaluate_javascript(w,s,-1,NULL,NULL,NULL,NULL,NULL);} g_timeout_add(200,run,w); return FALSE; }
static void load(WebKitWebView*w, WebKitLoadEvent e, gpointer u){ if(e==WEBKIT_LOAD_FINISHED && script) g_timeout_add(200,stop,w); }
int main(int c,char**v){ gtk_init(&c,&v); GtkWidget*win=gtk_window_new(GTK_WINDOW_TOPLEVEL); gtk_window_set_default_size(GTK_WINDOW(win),atoi(v[2]),atoi(v[3]));
 GtkWidget*w=webkit_web_view_new(); WebKitSettings*s=webkit_web_view_get_settings(WEBKIT_WEB_VIEW(w)); webkit_settings_set_allow_file_access_from_file_urls(s,TRUE); webkit_settings_set_enable_write_console_messages_to_stdout(s,TRUE);
 if(c>4){ g_file_get_contents(v[4],(char**)&script,NULL,NULL);} g_signal_connect(w,"load-changed",G_CALLBACK(load),NULL); g_signal_connect(win,"destroy",gtk_main_quit,NULL);
 gtk_container_add(GTK_CONTAINER(win),w); gtk_widget_show_all(win); char*p=realpath(v[1],NULL); char*u=g_filename_to_uri(p,NULL,NULL); webkit_web_view_load_uri(WEBKIT_WEB_VIEW(w),u); gtk_main(); return 0; }
