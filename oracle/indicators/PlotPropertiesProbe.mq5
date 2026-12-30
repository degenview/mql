// Original MT5 oracle indicator: plot property defaults, setters and getter errors.
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 18
#property indicator_type1 DRAW_NONE
#property indicator_type2 DRAW_LINE
#property indicator_type3 DRAW_SECTION
#property indicator_type4 DRAW_HISTOGRAM
#property indicator_type5 DRAW_ARROW
#property indicator_type6 DRAW_HISTOGRAM2
#property indicator_type7 DRAW_ZIGZAG
#property indicator_type8 DRAW_FILLING
#property indicator_type9 DRAW_BARS
#property indicator_type10 DRAW_CANDLES
#property indicator_type11 DRAW_COLOR_LINE
#property indicator_type12 DRAW_COLOR_SECTION
#property indicator_type13 DRAW_COLOR_HISTOGRAM
#property indicator_type14 DRAW_COLOR_HISTOGRAM2
#property indicator_type15 DRAW_COLOR_ARROW
#property indicator_type16 DRAW_COLOR_ZIGZAG
#property indicator_type17 DRAW_COLOR_BARS
#property indicator_type18 DRAW_COLOR_CANDLES

int g_file = INVALID_HANDLE;
double Buf[];

void W(const string key, const string value) { FileWriteString(g_file, key + "=" + value + "\r\n"); }

void DumpPlot(const string key, const int plot)
{
   ResetLastError();
   long d = PlotIndexGetInteger(plot, PLOT_DRAW_TYPE);
   int de = GetLastError();
   ResetLastError();
   long arrow = PlotIndexGetInteger(plot, PLOT_ARROW);
   int ae = GetLastError();
   ResetLastError();
   long arrow_shift = PlotIndexGetInteger(plot, PLOT_ARROW_SHIFT);
   int ase = GetLastError();
   ResetLastError();
   long draw_begin = PlotIndexGetInteger(plot, PLOT_DRAW_BEGIN);
   int be = GetLastError();
   ResetLastError();
   long show_data = PlotIndexGetInteger(plot, PLOT_SHOW_DATA);
   int sde = GetLastError();
   ResetLastError();
   long shift = PlotIndexGetInteger(plot, PLOT_SHIFT);
   int she = GetLastError();
   ResetLastError();
   long style = PlotIndexGetInteger(plot, PLOT_LINE_STYLE);
   int ste = GetLastError();
   ResetLastError();
   long width = PlotIndexGetInteger(plot, PLOT_LINE_WIDTH);
   int we = GetLastError();
   ResetLastError();
   long colors = PlotIndexGetInteger(plot, PLOT_COLOR_INDEXES);
   int ce = GetLastError();
   ResetLastError();
   long color0 = PlotIndexGetInteger(plot, PLOT_LINE_COLOR, 0);
   int c0e = GetLastError();
   ResetLastError();
   long color1 = PlotIndexGetInteger(plot, PLOT_LINE_COLOR, 1);
   int c1e = GetLastError();
   W(key,
     "draw=" + IntegerToString(d) + "," + IntegerToString(de) +
     ",arrow=" + IntegerToString(arrow) + "," + IntegerToString(ae) +
     ",ashift=" + IntegerToString(arrow_shift) + "," + IntegerToString(ase) +
     ",begin=" + IntegerToString(draw_begin) + "," + IntegerToString(be) +
     ",show=" + IntegerToString(show_data) + "," + IntegerToString(sde) +
     ",shift=" + IntegerToString(shift) + "," + IntegerToString(she) +
     ",style=" + IntegerToString(style) + "," + IntegerToString(ste) +
     ",width=" + IntegerToString(width) + "," + IntegerToString(we) +
     ",colors=" + IntegerToString(colors) + "," + IntegerToString(ce) +
     ",c0=" + IntegerToString(color0) + "," + IntegerToString(c0e) +
     ",c1=" + IntegerToString(color1) + "," + IntegerToString(c1e));
}

int OnInit()
{
   SetIndexBuffer(0, Buf, INDICATOR_DATA);
   return INIT_SUCCEEDED;
}

int OnCalculate(const int rates_total,
                const int prev_calculated,
                const datetime &time[],
                const double &open[],
                const double &high[],
                const double &low[],
                const double &close[],
                const long &tick_volume[],
                const long &volume[],
                const int &spread[])
{
   if(g_file == INVALID_HANDLE && rates_total > 0)
   {
      g_file = FileOpen("plot_properties_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
      if(g_file == INVALID_HANDLE) return rates_total;
      for(int p = 0; p < 18; p++)
         DumpPlot("P." + IntegerToString(p), p);

      // Setter return codes and edge cases on plot 1 (DRAW_LINE).
      ResetLastError();
      bool s_draw = PlotIndexSetInteger(1, PLOT_DRAW_TYPE, DRAW_SECTION);
      int e_draw = GetLastError();
      W("S.draw", "s=" + IntegerToString(s_draw ? 1 : 0) + ",e=" + IntegerToString(e_draw));
      ResetLastError();
      bool s_badprop = PlotIndexSetInteger(1, (ENUM_PLOT_PROPERTY_INTEGER)9999, 1);
      int e_badprop = GetLastError();
      W("S.badprop", "s=" + IntegerToString(s_badprop ? 1 : 0) + ",e=" + IntegerToString(e_badprop));
      ResetLastError();
      long g_badprop = PlotIndexGetInteger(1, (ENUM_PLOT_PROPERTY_INTEGER)9999);
      int ge_badprop = GetLastError();
      W("G.badprop", "v=" + IntegerToString(g_badprop) + ",e=" + IntegerToString(ge_badprop));
      ResetLastError();
      long g_badplot = PlotIndexGetInteger(99, PLOT_DRAW_TYPE);
      int ge_badplot = GetLastError();
      W("G.badplot", "v=" + IntegerToString(g_badplot) + ",e=" + IntegerToString(ge_badplot));
      ResetLastError();
      bool s_badplot = PlotIndexSetInteger(-1, PLOT_DRAW_TYPE, DRAW_LINE);
      int e_badplot = GetLastError();
      W("S.badplot", "s=" + IntegerToString(s_badplot ? 1 : 0) + ",e=" + IntegerToString(e_badplot));
      ResetLastError();
      bool s_double_bad = PlotIndexSetDouble(1, (ENUM_PLOT_PROPERTY_DOUBLE)9999, 1.0);
      int e_double_bad = GetLastError();
      W("S.double.bad", "s=" + IntegerToString(s_double_bad ? 1 : 0) + ",e=" + IntegerToString(e_double_bad));
      ResetLastError();
      bool s_string_bad = PlotIndexSetString(1, (ENUM_PLOT_PROPERTY_STRING)9999, "x");
      int e_string_bad = GetLastError();
      W("S.string.bad", "s=" + IntegerToString(s_string_bad ? 1 : 0) + ",e=" + IntegerToString(e_string_bad));

      // Try setting every observable property on plot 1 and read back.
      int ids[] = {0, 1, 2, 3, 5, 7, 8, 9, 10, 11};
      int vals[] = {233, 5, 7, 4, 0, 3, 2, 4, 6, 0x123456};
      for(int i = 0; i < ArraySize(ids); i++)
      {
         ResetLastError();
         bool ok = PlotIndexSetInteger(1, (ENUM_PLOT_PROPERTY_INTEGER)ids[i], vals[i]);
         int se = GetLastError();
         ResetLastError();
         long got = PlotIndexGetInteger(1, (ENUM_PLOT_PROPERTY_INTEGER)ids[i]);
         int ge = GetLastError();
         W("T." + IntegerToString(ids[i]),
           "s=" + IntegerToString(ok ? 1 : 0) + ",se=" + IntegerToString(se) +
           ",v=" + IntegerToString(got) + ",ge=" + IntegerToString(ge));
      }
      ResetLastError();
      bool sd = PlotIndexSetDouble(1, PLOT_EMPTY_VALUE, 12.5);
      int sde = GetLastError();
      W("T.empty", "s=" + IntegerToString(sd ? 1 : 0) + ",se=" + IntegerToString(sde));
      ResetLastError();
      bool ss = PlotIndexSetString(1, PLOT_LABEL, "AA;BB");
      int sse = GetLastError();
      W("T.label", "s=" + IntegerToString(ss ? 1 : 0) + ",se=" + IntegerToString(sse));
      W("const.EMPTY_VALUE_gt_1e308", EMPTY_VALUE > 1.0e308 ? "1" : "0");
      W("done", "1");
   }
   return rates_total;
}
