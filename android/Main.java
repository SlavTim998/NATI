package online.mnati.archive;

import android.app.*;
import android.content.*;
import android.database.Cursor;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;
import android.view.*;
import android.widget.*;
import java.io.*;
import java.util.*;

public class Main extends Activity {
    static final int INK=0xff10243a, GREEN=0xff007763, GRAY=0xff46616a, WHITE=0xffffffff;
    static final int SELECT=10, OPEN=11, SAVE=12, TREE=13;
    LinearLayout body;
    TextView status, listing;
    ProgressBar bar;
    Button pack,open,extract,save;
    File root;
    boolean busy=false;
    int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
    GradientDrawable card(int color){
        GradientDrawable g=new GradientDrawable();
        g.setColor(color); g.setCornerRadius(dp(18));return g;
    }
    void add(View v,int gap){
        LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);
        p.topMargin=dp(gap);body.addView(v,p);
    }
    TextView label(String s,int sp,int color,int gap){
        TextView v=new TextView(this);v.setText(s);v.setTextSize(sp);v.setTextColor(color);
        v.setLineSpacing(dp(2),1);add(v,gap);return v;
    }
    Button action(String name,int color,int code){
        Button b=new Button(this);b.setText(name);b.setTextColor(WHITE);b.setTextSize(16);
        b.setAllCaps(false);b.setBackground(card(color));b.setMinHeight(dp(56));
        b.setOnClickListener(v->choose(code));add(b,12);return b;
    }
    @Override public void onCreate(Bundle b){
        super.onCreate(b);
        ScrollView sc=new ScrollView(this);sc.setBackgroundColor(0xffeff7f5);
        sc.setOnApplyWindowInsetsListener((v,i)->{
            v.setPadding(i.getSystemWindowInsetLeft(),i.getSystemWindowInsetTop(),i.getSystemWindowInsetRight(),i.getSystemWindowInsetBottom());return i;
        });
        body=new LinearLayout(this);body.setOrientation(LinearLayout.VERTICAL);
        body.setPadding(dp(20),dp(20),dp(20),dp(32));sc.addView(body);setContentView(sc);
        TextView title=label("NATI",32,INK,0);title.setTypeface(Typeface.DEFAULT_BOLD);
        android.graphics.drawable.Drawable icon=getDrawable(getApplicationInfo().icon);
        icon.setBounds(0,0,dp(48),dp(48));title.setCompoundDrawables(icon,null,null,null);
        title.setCompoundDrawablePadding(dp(12));title.setGravity(Gravity.CENTER_VERTICAL);
        label("АРХИВАТОР    /    1.0.21.12.26.6.beta",12,GREEN,8);
        label("Файлы и архивы",25,INK,24).setTypeface(Typeface.DEFAULT_BOLD);
        label("Выберите несколько файлов для сжатия или откройте .nati для проверки и распаковки.",15,GRAY,6);
        pack=action("＋   Создать архив",GREEN,SELECT);
        open=action("Открыть и проверить .nati",INK,OPEN);
        bar=new ProgressBar(this,null,android.R.attr.progressBarStyleHorizontal);
        bar.setIndeterminate(true);add(bar,12);bar.setVisibility(View.GONE);
        status=label("Обработка на устройстве",17,INK,22);status.setTypeface(Typeface.DEFAULT_BOLD);
        extract=action("Распаковать всё в папку…",GREEN,TREE);extract.setVisibility(View.GONE);
        save=action("Сохранить архив…",GREEN,SAVE);save.setVisibility(View.GONE);
        listing=label("Для начала выберите действие выше. Исходные файлы останутся на месте.",15,GRAY,12);
        listing.setPadding(dp(16),dp(16),dp(16),dp(16));listing.setBackground(card(WHITE));listing.setTextIsSelectable(true);
        root=new File(getCacheDir(),"job-"+UUID.randomUUID());root.mkdirs();
    }
    void choose(int code){
        if(busy)return;
        Intent i=new Intent(code==TREE?Intent.ACTION_OPEN_DOCUMENT_TREE:code==SAVE?Intent.ACTION_CREATE_DOCUMENT:Intent.ACTION_OPEN_DOCUMENT);
        if(code!=TREE)i.addCategory(Intent.CATEGORY_OPENABLE).setType(code==SAVE?"application/octet-stream":"*/*");
        if(code==SELECT)i.putExtra(Intent.EXTRA_ALLOW_MULTIPLE,true);
        if(code==SAVE)i.putExtra(Intent.EXTRA_TITLE,"Archive.nati");
        try{startActivityForResult(i,code);}catch(Exception e){status.setText("Системный выбор файлов недоступен");}
    }
    String name(Uri u)throws IOException{
        try(Cursor c=getContentResolver().query(u,new String[]{OpenableColumns.DISPLAY_NAME},null,null,null)){
            if(c!=null && c.moveToFirst()){
                String s=c.getString(0);
                if(s!=null && !s.isEmpty() && !s.equals(".") && !s.equals("..") && !s.contains("/") && !s.contains("\\"))return s;
            }
        }
        throw new IOException("Невозможно прочитать имя файла");
    }
    void transfer(InputStream in,OutputStream out)throws IOException{
        try(InputStream i=in;OutputStream o=out){
            if(i==null || o==null)throw new IOException("Нет доступа к документу");
            byte[] buf=new byte[65536];int n;
            while((n=i.read(buf))!=-1){o.write(buf,0,n);}
        }
    }
    void read(Uri u,File f)throws IOException{
        if(!f.createNewFile())throw new IOException("Повтор имени файла");
        try(InputStream in=getContentResolver().openInputStream(u)){transfer(in,new FileOutputStream(f));}
    }
    void write(File f,Uri u)throws IOException{
        try(InputStream in=new FileInputStream(f)){transfer(in,getContentResolver().openOutputStream(u,"wt"));}
    }
    Uri create(Uri parent,String name,boolean dir)throws IOException{
        Uri u=DocumentsContract.createDocument(getContentResolver(),parent,dir?DocumentsContract.Document.MIME_TYPE_DIR:"application/octet-stream",name);
        if(u==null)throw new IOException("Не удалось создать "+name);
        return u;
    }
    void export(File dir,Uri dest)throws IOException{
        File[] children=dir.listFiles();if(children==null)throw new IOException("Не удалось прочитать папку");
        for(File file:children){
            Uri child=create(dest,file.getName(),file.isDirectory());
            if(file.isDirectory())export(file,child);else write(file,child);
        }
    }
    void clear(File f){
        File[] files=f.listFiles();if(files!=null)for(File child:files)clear(child);
        f.delete();
    }
    void loading(boolean val){
        busy=val;bar.setVisibility(val?View.VISIBLE:View.GONE);
        for(Button b:new Button[]{pack,open,save,extract}){b.setEnabled(!val);b.setAlpha(val?.55f:1f);}
    }
    @Override protected void onActivityResult(int op,int result,Intent data){
        super.onActivityResult(op,result,data);
        if(result!=RESULT_OK || data==null || busy)return;
        final ArrayList<Uri> uris=new ArrayList<>();
        ClipData clips=data.getClipData();
        if(op==SELECT && clips!=null){for(int k=0;k<clips.getItemCount();k++)uris.add(clips.getItemAt(k).getUri());}
        else if(data.getData()!=null)uris.add(data.getData());
        if(uris.isEmpty())return;
        loading(true);status.setText(op==TREE?"Распаковка…":op==SELECT?"Сжатие…":op==SAVE?"Сохранение…":"Проверка архива…");
        if(op==SELECT || op==OPEN){extract.setVisibility(View.GONE);save.setVisibility(View.GONE);listing.setText("Дождитесь завершения операции.");}
        new Thread(null,()->{
            try{
                Uri uri=uris.get(0);String text;
                if(op==OPEN || op==SELECT){
                    clear(root);if(!root.mkdirs())throw new IOException("Недоступна временная папка");
                }
                if(op==SELECT){
                    File input=new File(root,"input");input.mkdir();
                    for(Uri u:uris)read(u,new File(input,name(u)));
                    text=Core.run(root.getPath(),0);clear(input);
                }else if(op==OPEN){
                    read(uri,new File(root,"input.nati"));text=Core.run(root.getPath(),1);
                }else if(op==SAVE){
                    write(new File(root,"output.nati"),uri);text="Архив сохранён в выбранном месте.";
                }else{
                    File dir=new File(root,"input_NATI");clear(dir);
                    try{
                        Core.run(root.getPath(),2);
                        Uri parent=DocumentsContract.buildDocumentUriUsingTree(uri,DocumentsContract.getTreeDocumentId(uri));
                        String target="NATI_"+System.currentTimeMillis();
                        export(dir,create(parent,target,true));text="Создана папка "+target;
                    }finally{clear(dir);}
                }
                final String detail=text;
                runOnUiThread(()->{
                    loading(false);listing.setText(detail);
                    status.setText(op==OPEN?"Целостность подтверждена":op==SELECT?"Архив готов к сохранению":"Готово");
                    if(op==OPEN)extract.setVisibility(View.VISIBLE);
                    if(op==SELECT){save.setVisibility(View.VISIBLE);choose(SAVE);}
                    if(op==SAVE)save.setVisibility(View.GONE);
                });
            }catch(Exception e){
                runOnUiThread(()->{loading(false);status.setText("Операция не завершена");listing.setText(String.valueOf(e.getMessage())+(op==TREE||op==SAVE?"\nПроверьте папку назначения. Часть данных могла сохраниться.":""));});
            }finally{if(isDestroyed())clear(root);}
        },"NATI",8*1024*1024).start();
    }
    @Override protected void onDestroy(){if(!busy)clear(root);super.onDestroy();}
}
