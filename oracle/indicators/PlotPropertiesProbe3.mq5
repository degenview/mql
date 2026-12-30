// Original MT5 oracle indicator: default color lists, color-index changes and arrow switching.
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 2

int g_file = INVALID_HANDLE;
double B0[];

void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }

int OnInit()
{
   SetIndexBuffer(0, B0, INDICATOR_DATA);
   return INIT_SUCCEEDED;
}

int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[],
                const double &open[], const double &high[], const double &low[], const double &close[],
                const long &tick_volume[], const long &volume[], const int &spread[])
{
   if(g_file == INVALID_HANDLE && rates_total > 0)
   {
      g_file = FileOpen("plot_properties_probe3.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
      if(g_file == INVALID_HANDLE) return rates_total;

      ResetLastError();
      long c2 = PlotIndexGetInteger(0, PLOT_LINE_COLOR);
      W("def.color2", IntegerToString(c2) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      long c0 = PlotIndexGetInteger(0, PLOT_LINE_COLOR, 0);
      W("def.color0", IntegerToString(c0) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      long ci = PlotIndexGetInteger(0, PLOT_COLOR_INDEXES);
      W("def.indexes", IntegerToString(ci) + "," + IntegerToString(GetLastError()));

      ResetLastError();
      bool s1 = PlotIndexSetInteger(0, PLOT_LINE_COLOR, 0x112233);
      int e1 = GetLastError();
      ResetLastError();
      long g1 = PlotIndexGetInteger(0, PLOT_LINE_COLOR);
      int ge1 = GetLastError();
      ResetLastError();
      long g1m = PlotIndexGetInteger(0, PLOT_LINE_COLOR, 0);
      int ge1m = GetLastError();
      W("set.color3", IntegerToString(s1 ? 1 : 0) + "," + IntegerToString(e1) + "," +
                      IntegerToString(g1) + "," + IntegerToString(ge1) + "," +
                      IntegerToString(g1m) + "," + IntegerToString(ge1m));

      ResetLastError();
      bool s2 = PlotIndexSetInteger(0, PLOT_LINE_COLOR, 1, 0x445566);
      int e2 = GetLastError();
      ResetLastError();
      long g2 = PlotIndexGetInteger(0, PLOT_LINE_COLOR);
      int ge2 = GetLastError();
      ResetLastError();
      long g2m = PlotIndexGetInteger(0, PLOT_LINE_COLOR, 1);
      int ge2m = GetLastError();
      W("set.color4", IntegerToString(s2 ? 1 : 0) + "," + IntegerToString(e2) + "," +
                      IntegerToString(g2) + "," + IntegerToString(ge2) + "," +
                      IntegerToString(g2m) + "," + IntegerToString(ge2m));

      ResetLastError();
      long ci2 = PlotIndexGetInteger(0, PLOT_COLOR_INDEXES);
      W("color.indexes.after", IntegerToString(ci2) + "," + IntegerToString(GetLastError()));
      ResetLastError();
      bool sci = PlotIndexSetInteger(0, PLOT_COLOR_INDEXES, 4);
      W("set.indexes4", IntegerToString(sci ? 1 : 0) + "," + IntegerToString(GetLastError()));
      for(int k = 0; k < 4; k++)
      {
         ResetLastError();
         long ck = PlotIndexGetInteger(0, PLOT_LINE_COLOR, k);
         W("indexes.color." + IntegerToString(k), IntegerToString(ck) + "," + IntegerToString(GetLastError()));
      }

      PlotIndexSetInteger(0, PLOT_ARROW, 233);
      ResetLastError();
      PlotIndexSetInteger(0, PLOT_DRAW_TYPE, DRAW_ARROW);
      long a1 = PlotIndexGetInteger(0, PLOT_ARROW);
      int ae1 = GetLastError();
      PlotIndexSetInteger(0, PLOT_DRAW_TYPE, DRAW_LINE);
      PlotIndexSetInteger(0, PLOT_DRAW_TYPE, DRAW_ARROW);
      ResetLastError();
      long a2 = PlotIndexGetInteger(0, PLOT_ARROW);
      int ae2 = GetLastError();
      W("arrow.preset", IntegerToString(a1) + "," + IntegerToString(ae1) + "," +
                        IntegerToString(a2) + "," + IntegerToString(ae2));

      ResetLastError();
      long ci3 = PlotIndexGetInteger(0, PLOT_COLOR_INDEXES);
      W("switch.colors", IntegerToString(ci3) + "," + IntegerToString(GetLastError()));
      PlotIndexSetInteger(0, PLOT_DRAW_TYPE, DRAW_COLOR_LINE);
      ResetLastError();
      long ci4 = PlotIndexGetInteger(0, PLOT_COLOR_INDEXES);
      W("switch.colorline.indexes", IntegerToString(ci4) + "," + IntegerToString(GetLastError()));
      W("done", "1");
   }
   return rates_total;
}
