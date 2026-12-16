package io.github.foidslayer1337.aegis.companion;

import android.app.Activity;
import android.content.Intent;
import android.content.ActivityNotFoundException;
import android.graphics.Color;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.view.WindowInsets;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import java.io.InputStream;
import java.time.Instant;
import java.time.ZoneOffset;
import java.time.format.DateTimeFormatter;
import java.util.Locale;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

public final class ReportActivity extends Activity {
    private static final int OPEN_REPORT = 17;
    private static final int BG = Color.rgb(8,13,18);
    private static final int PANEL = Color.rgb(17,26,34);
    private static final int TEXT = Color.rgb(232,242,241);
    private static final int DIM = Color.rgb(167,186,195);
    private static final int GREEN = Color.rgb(118,239,169);
    private static final int BLUE = Color.rgb(131,187,255);
    private static final int AMBER = Color.rgb(253,197,122);
    private final ExecutorService worker = Executors.newSingleThreadExecutor();
    private LinearLayout content;
    private TextView status;
    private Button select;
    private Button clear;
    private Reports.Report report;
    private boolean ready;
    private final boolean polish = Locale.getDefault().getLanguage().equals("pl");

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        ScrollView scroll = new ScrollView(this);
        scroll.setFillViewport(true);
        scroll.setBackgroundColor(BG);
        scroll.setOnApplyWindowInsetsListener((view,insets)->{
            if (Build.VERSION.SDK_INT >= 30) {
                android.graphics.Insets bars = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                view.setPadding(bars.left,bars.top,bars.right,bars.bottom);
            } else {
                view.setPadding(0,insets.getSystemWindowInsetTop(),0,insets.getSystemWindowInsetBottom());
            }
            return insets;
        });
        LinearLayout root = column();
        root.setPadding(dp(20),dp(26),dp(20),dp(22));
        scroll.addView(root);
        setContentView(scroll);
        add(root, text("AEGIS",30,GREEN,true),0);
        add(root, text(t("Raporty offline","Offline reports"),17,TEXT,false),5);
        add(root, text(t("Otwórz raport JSON wyeksportowany z AEGIS Desktop. Odczyt pozostaje w pamięci na czas widoku.",
            "Open a JSON report exported by AEGIS Desktop. The report stays in memory while this screen is open."),14,DIM,false),12);
        select = button(t("Otwórz raport JSON","Open JSON report"));
        select.setOnClickListener(v->choose());
        add(root,select,12);
        clear = button(t("Zamknij raport","Close report"));
        clear.setVisibility(View.GONE);
        clear.setOnClickListener(v->{report=null;present();});
        add(root,clear,4);
        status=text("",13,AMBER,false);
        add(root,status,5);
        content=column();
        add(root,content,12);
        Object previous = getLastNonConfigurationInstance();
        if (previous instanceof Reports.Report) report = (Reports.Report) previous;
        present();
        ready = true;
    }

    @Override public Object onRetainNonConfigurationInstance() { return report; }

    private void choose() {
        Intent picker = new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*")
            .addCategory(Intent.CATEGORY_OPENABLE);
        picker.putExtra(Intent.EXTRA_MIME_TYPES,new String[]{"application/json","text/plain","application/octet-stream"});
        picker.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        try { startActivityForResult(picker,OPEN_REPORT); }
        catch (ActivityNotFoundException e) { status.setText(t("Brak lokalnego selektora plików.","File picker unavailable.")); }
    }

    @Override protected void onActivityResult(int requestCode,int resultCode,Intent data) {
        super.onActivityResult(requestCode,resultCode,data);
        if(!ready || requestCode!=OPEN_REPORT || resultCode!=RESULT_OK || data==null)return;
        Uri uri=data.getData();
        if(uri==null || !"content".equals(uri.getScheme()))return;
        select.setEnabled(false);
        status.setText(t("Odczyt pliku…","Reading file…"));
        worker.execute(()->{
            Reports.Report result=null;
            try {
                InputStream stream=getContentResolver().openInputStream(uri);
                if (stream!=null) result=Reports.read(stream);
            } catch (Exception ignored) {
                // Report content, provider errors and paths do not go to logcat.
            }
            Reports.Report parsed=result;
            runOnUiThread(()->{
                if(!ready || isFinishing())return;
                select.setEnabled(true);
                if(parsed==null){
                    status.setText(t("Nie udało się odczytać tego raportu AEGIS. Sprawdź typ pliku i rozmiar (maks. 256 KiB).",
                        "Could not read this AEGIS report. Check the file format and size (up to 256 KiB)."));
                    return;
                }
                report=parsed;
                present();
            });
        });
    }

    private void present() {
        content.removeAllViews();
        status.setText("");
        clear.setVisibility(report==null ? View.GONE : View.VISIBLE);
        if (report instanceof Reports.Activity) renderActivity((Reports.Activity) report);
        if (report instanceof Reports.Audit) renderAudit((Reports.Audit) report);
    }

    private void renderActivity(Reports.Activity activity) {
        long received = 0, sent = 0, samples = 0, observed = 0;
        boolean anyRx = false, anyTx = false;
        for (Reports.Bin b : activity.rows()) {
            samples += b.samples();
            observed += b.observed();
            if (b.rx()!=null) { received = saturatedAdd(received,b.rx()); anyRx = true; }
            if (b.tx()!=null) { sent = saturatedAdd(sent,b.tx()); anyTx = true; }
        }
        LinearLayout summary=panel();
        add(summary,text(t("Obserwowany transfer","Observed traffic"),17,TEXT,true),0);
        add(summary,text("RX  "+bytes(anyRx ? received:null)+"   TX  "+bytes(anyTx ? sent:null),15,GREEN,true),9);
        add(summary,text(samples+" "+t("próbek","samples")+" · "+(observed/60000)+" "+t("min obserwacji","min observed"),13,DIM,false),8);
        if(anyRx||anyTx){
            TrafficChart chart = new TrafficChart(activity);
            LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(-1, dp(115));
            lp.topMargin = dp(15);
            summary.addView(chart,lp);
            add(summary,text(t("RX zielony   /   TX niebieski","RX green   /   TX blue"),12,DIM,true),8);
        }
        add(content,summary,0);
        for(Reports.Bin b:activity.rows()){
            LinearLayout row=panel();
            ZoneOffset offset=ZoneOffset.ofTotalSeconds(b.offset()*60);
            String at=DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm xxx",Locale.ROOT)
                .format(Instant.ofEpochMilli(b.start()).atOffset(offset));
            add(row,text(at,14,TEXT,true),0);
            add(row,text("RX "+bytes(b.rx())+"  /  TX "+bytes(b.tx()),14,GREEN,true),7);
            add(row,text("CPU "+pct(b.cpu())+"   RAM "+pct(b.ram())+"   GPU "+pct(b.gpu()),13,DIM,true),8);
            add(row,text("TCP "+(b.tcp()==null ? "—":b.tcp())+" · "+b.samples()+" "+t("próbek","samples"),12,DIM,false),7);
            add(content,row,9);
        }
    }

    private void renderAudit(Reports.Audit audit) {
        add(content,text(t("Audyt systemu","System audit"),18,TEXT,true),0);
        String time=DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm xxx",Locale.ROOT)
            .format(Instant.ofEpochMilli(audit.at()).atOffset(ZoneOffset.UTC));
        add(content,text(time,13,DIM,true),8);
        for(Reports.AuditRow c:audit.rows()){
            LinearLayout row=panel();
            add(row,text(checkName(c.id()),14,TEXT,true),0);
            String result = c.value()==null ? t("Brak odczytu","No reading") :
                c.value()==c.expected() ? t("Spełnione","Met") : t("Sprawdź","Review");
            int color = c.value()==null ? DIM : c.value()==c.expected() ? GREEN : AMBER;
            add(row,text(result,14,color,false),6);
            add(row,text(t("Odczytano ","Observed ")+(c.value()==null ? "—":c.value())+" · "+t("oczekiwano ","expected ")+c.expected(),12,DIM,false),5);
            add(content,row,9);
        }
    }

    private String checkName(String id){
        return switch(id){
            case "aslr" -> "ASLR";
            case "symlinks" -> t("Dowiązania symboliczne","Symbolic links");
            case "hardlinks" -> t("Dowiązania twarde","Hard links");
            case "selinux" -> "SELinux";
            case "defender" -> "Microsoft Defender";
            case "standard" -> t("Uprawnienia procesu","Process privileges");
            case "domain" -> t("Zapora · domena","Firewall · domain");
            case "private" -> t("Zapora · prywatny","Firewall · private");
            case "public" -> t("Zapora · publiczny","Firewall · public");
            case "secureboot" -> "Secure Boot";
            default -> id;
        };
    }

    private final class TrafficChart extends View {
        private final Reports.Activity data;
        private final Paint ink = new Paint(Paint.ANTI_ALIAS_FLAG);

        TrafficChart(Reports.Activity activity){
            super(ReportActivity.this);
            data=activity;
            setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO);
        }

        @Override protected void onDraw(Canvas canvas){
            super.onDraw(canvas);
            float baseline = getHeight() - dp(5);
            ink.setColor(DIM);
            ink.setStrokeWidth(1);
            canvas.drawLine(0,baseline,getWidth(),baseline,ink);
            double maximum = 1;
            for (Reports.Bin b : data.rows()){
                if (b.rx()!=null) maximum=Math.max(maximum,b.rx());
                if (b.tx()!=null) maximum=Math.max(maximum,b.tx());
            }
            float step = getWidth()/(float)data.rows().size();
            int i = 0;
            for (Reports.Bin b : data.rows()){
                drawBar(canvas,i*step+step*.12f,baseline,step*.33f,b.rx(),maximum,GREEN);
                drawBar(canvas,i*step+step*.5f,baseline,step*.33f,b.tx(),maximum,BLUE);
                i++;
            }
        }

        private void drawBar(Canvas canvas,float x,float y,float width,Long bytes,double max,int color){
            if (bytes==null||bytes==0)return;
            ink.setColor(color);
            float height=(float)(bytes/max)*(y-dp(6));
            canvas.drawRect(x,y-Math.max(1,height),x+width,y,ink);
        }
    }

    private LinearLayout column(){
        LinearLayout result=new LinearLayout(this);
        result.setOrientation(LinearLayout.VERTICAL);
        return result;
    }

    private LinearLayout panel() {
        LinearLayout result=column();
        result.setPadding(dp(14),dp(13),dp(14),dp(13));
        GradientDrawable surface=new GradientDrawable();
        surface.setColor(PANEL);
        surface.setCornerRadius(dp(7));
        surface.setStroke(dp(1),Color.rgb(41,63,69));
        result.setBackground(surface);
        return result;
    }

    private TextView text(String value,int sp,int color,boolean mono) {
        TextView v=new TextView(this);
        v.setText(value);
        v.setTextSize(sp);
        v.setTextColor(color);
        if(mono)v.setTypeface(Typeface.MONOSPACE);
        return v;
    }

    private Button button(String label) {
        Button b=new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextColor(BG);
        b.setBackgroundTintList(android.content.res.ColorStateList.valueOf(GREEN));
        return b;
    }

    private void add(LinearLayout parent, View child, int margin) {
        LinearLayout.LayoutParams lp=new LinearLayout.LayoutParams(-1,-2);
        lp.topMargin=dp(margin);
        parent.addView(child,lp);
    }

    private static long saturatedAdd(long a,long b){ return b > Long.MAX_VALUE-a ? Long.MAX_VALUE : a+b; }
    private static String bytes(Long n){
        if(n==null)return "—";
        double value=n;
        String unit="B";
        for(String candidate:new String[]{"KiB","MiB","GiB","TiB","PiB","EiB"}){
            if(value<1024)break;
            value/=1024;
            unit=candidate;
        }
        return String.format(Locale.getDefault(),"%.1f %s",value,unit);
    }
    private static String pct(Double d){ return d==null ? "—" : String.format(Locale.getDefault(),"%.0f%%",d); }
    private String t(String pl,String en){ return polish ? pl : en; }
    private int dp(int value){ return Math.round(value * getResources().getDisplayMetrics().density); }
    @Override public void onDestroy(){ ready=false; worker.shutdownNow(); super.onDestroy(); }
}
