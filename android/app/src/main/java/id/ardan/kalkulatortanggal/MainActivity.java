package id.ardan.kalkulatortanggal;
import android.app.*;
import android.graphics.Color;
import android.os.Bundle;
import android.text.InputType;
import android.widget.*;
import java.text.SimpleDateFormat;
import java.util.*;

public class MainActivity extends Activity {
    Ui ui;Calendar start=Calendar.getInstance(),end=Calendar.getInstance();
    TextView startText,endText;EditText days;LinearLayout result;
    final SimpleDateFormat fmt=new SimpleDateFormat("EEEE, d MMMM yyyy",new Locale("id","ID"));
    protected void onCreate(Bundle b){super.onCreate(b);ui=new Ui(this,Color.rgb(185,28,28));
      getWindow().setStatusBarColor(ui.bg);getWindow().setNavigationBarColor(ui.bg);
      LinearLayout c=ui.column();ui.header(c,"31","Kalkulator Tanggal","Selisih, umur, dan tambah hari");
      LinearLayout card=ui.card();card.addView(ui.label("Tanggal awal"));startText=ui.text("",16,ui.ink,true);ui.add(card,startText,6);
      Button pickStart=ui.secondary("Pilih tanggal awal");pickStart.setOnClickListener(v->pick(start,startText));ui.add(card,pickStart,10);
      ui.space(card,16);card.addView(ui.label("Tanggal akhir / lahir"));endText=ui.text("",16,ui.ink,true);ui.add(card,endText,6);
      Button pickEnd=ui.secondary("Pilih tanggal akhir");pickEnd.setOnClickListener(v->pick(end,endText));ui.add(card,pickEnd,10);ui.add(c,card);
      refresh();
      LinearLayout add=ui.card();add.addView(ui.label("Tambah / kurang hari"));
      days=ui.input("Contoh 30 atau -7",InputType.TYPE_CLASS_NUMBER|InputType.TYPE_NUMBER_FLAG_SIGNED);ui.add(add,days,10);ui.add(c,add,14);
      Button go=ui.primary("Hitung");go.setOnClickListener(v->calculate());ui.add(c,go,16);
      result=ui.column();ui.add(c,result,20);setContentView(ui.screen(c,null));}
    void refresh(){startText.setText(fmt.format(start.getTime()));endText.setText(fmt.format(end.getTime()));}
    void pick(Calendar cal,TextView label){new DatePickerDialog(this,(v,y,m,d)->{
      cal.set(y,m,d,0,0,0);cal.set(Calendar.MILLISECOND,0);refresh();},cal.get(Calendar.YEAR),
      cal.get(Calendar.MONTH),cal.get(Calendar.DAY_OF_MONTH)).show();}
    void calculate(){result.removeAllViews();long diff=Math.round((end.getTimeInMillis()-start.getTimeInMillis())/86400000.0);
      ui.summary(result,"Selisih",Math.abs(diff)+" hari",diff>=0?"Tanggal akhir setelah tanggal awal":"Tanggal akhir sebelum tanggal awal");
      Calendar birth=(Calendar)end.clone(),today=Calendar.getInstance();int age=today.get(Calendar.YEAR)-birth.get(Calendar.YEAR);
      if(today.get(Calendar.DAY_OF_YEAR)<birth.get(Calendar.DAY_OF_YEAR))age--;
      ui.add(result,ui.listRow("◷","Umur dari tanggal akhir","Dihitung sampai hari ini",age>=0?age+" tahun":"Belum lahir",ui.ink),8);
      String text=days.getText().toString().trim();
      if(!text.isEmpty()){try{int n=Integer.parseInt(text);Calendar shifted=(Calendar)start.clone();shifted.add(Calendar.DAY_OF_YEAR,n);
          ui.add(result,ui.listRow(n>=0?"+":"−","Tanggal awal "+(n>=0?"ditambah ":"dikurang ")+Math.abs(n)+" hari",
            fmt.format(shifted.getTime()),"",ui.ink),8);}
        catch(Exception e){ui.toast("Jumlah hari harus berupa angka");}}}
}
