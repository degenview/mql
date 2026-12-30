// Original MT5 oracle indicator: color lists, labels and draw-type switching properties.
#property indicator_chart_window
#property indicator_buffers 4
#property indicator_plots 3
#property indicator_type1 DRAW_COLOR_LINE
#property indicator_color1 clrRed,clrBlue,clrLime
#property indicator_label1 "AA;BB"
#property indicator_type2 DRAW_ARROW
#property indicator_type3 DRAW_LINE

int g_file = INVALID_HANDLE;
double B0[], B1[], B2[], B3[];

void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }

int OnInit()
{
   SetIndexBuffer(0, B0, INDICATOR_DATA);
   SetIndexBuffer(1, B1, INDICATOR_COLOR_INDEX);
   SetIndexBuffer(2, B2, INDICATOR_DATA);
   SetIndexBuffer(3, B3, INDICATOR_DATA);
   return INIT_SUCCEEDED;
}

int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[],
                const double &open[], const double &high[], const double &low[], const double &close[],
                const long &tick_volume[], const long &volume[], const int &spread[])
{
   if(g_file == INVALID_HANDLE && rates_total > 0)
   {
      g_file = FileOpen("plot_properties_probe2.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
      if(g_file == INVALID_HANDLE) return rates_total;

      ResetLastError();
      long ci = PlotIndexGetInteger(0, PLOT_COLOR_INDEXES);
      W("color.indexes", IntegerToString(ci) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      long c2 = PlotIndexGetInteger(0, PLOT_LINE_COLOR);
      W("color.get2", IntegerToString(c2) + "," + IntegerToString(GetLastError()));
      for(int k = 0; k < 3; k++)
      {
         ResetLastError();
         long ck = PlotIndexGetInteger(0, PLOT_LINE_COLOR, k);
         W("color.get." + IntegerToString(k), IntegerToString(ck) + "," + IntegerToString(GetLastError()));
      }
      ResetLastError();
      bool sc = PlotIndexSetInteger(0, PLOT_LINE_COLOR, 1, 0x112233);
      W("color.set1", IntegerToString(sc ? 1 : 0) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      long c2b = PlotIndexGetInteger(0, PLOT_LINE_COLOR);
      W("color.get2b", IntegerToString(c2b) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      long c1b = PlotIndexGetInteger(0, PLOT_LINE_COLOR, 1);
      W("color.get1b", IntegerToString(c1b) + "," + IntegerToString(GetLastError()));

      ResetLastError();
      long a0 = PlotIndexGetInteger(0, PLOT_ARROW);
      W("switch.arrow.before", IntegerToString(a0) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      bool sd = PlotIndexSetInteger(0, PLOT_DRAW_TYPE, DRAW_ARROW);
      W("switch.toarrow", IntegerToString(sd ? 1 : 0) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      long a1 = PlotIndexGetInteger(0, PLOT_ARROW);
      long d1 = PlotIndexGetInteger(0, PLOT_DRAW_TYPE);
      W("switch.arrow.after", IntegerToString(a1) + "," + IntegerToString(d1) + "," + IntegerToString(GetLastError()));
      PlotIndexSetInteger(0, PLOT_DRAW_TYPE, DRAW_COLOR_LINE);
      ResetLastError();
      long a2 = PlotIndexGetInteger(0, PLOT_ARROW);
      W("switch.arrow.back", IntegerToString(a2) + "," + IntegerToString(GetLastError()));

      ResetLastError();
      long p2a = PlotIndexGetInteger(1, PLOT_ARROW);
      long p2d = PlotIndexGetInteger(1, PLOT_DRAW_TYPE);
      W("plot1.arrow", IntegerToString(p2a) + "," + IntegerToString(p2d) + "," + IntegerToString(GetLastError()));
      PlotIndexSetInteger(1, PLOT_DRAW_TYPE, DRAW_LINE);
      ResetLastError();
      long p2a2 = PlotIndexGetInteger(1, PLOT_ARROW);
      W("plot1.arrow.afterline", IntegerToString(p2a2) + "," + IntegerToString(GetLastError()));

      ResetLastError();
      bool setmod = PlotIndexSetInteger(0, PLOT_LINE_WIDTH, 2, 3);
      W("mod.width.set", IntegerToString(setmod ? 1 : 0) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      long getmod = PlotIndexGetInteger(0, PLOT_LINE_WIDTH, 2);
      W("mod.width.get", IntegerToString(getmod) + "," + IntegerToString(GetLastError()));
      long width = PlotIndexGetInteger(0, PLOT_LINE_WIDTH);
      W("mod.width.value", IntegerToString(width));

      ResetLastError();
      long badplot = PlotIndexGetInteger(3, PLOT_DRAW_TYPE);
      W("badplot", IntegerToString(badplot) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      bool setbad = PlotIndexSetDouble(3, PLOT_EMPTY_VALUE, 1.0);
      W("badplot.set", IntegerToString(setbad ? 1 : 0) + "," + IntegerToString(GetLastError()));
      W("done", "1");
   }
   return rates_total;
}
