// Original MT5 oracle indicator: IndicatorSet level property existence and timing rules.
#property indicator_chart_window
#property indicator_buffers 1
#property indicator_plots 1
double Buf[];
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void RunInit()
{
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 2);
   W("init.levels2", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("init.color0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELSTYLE, 0, 2);
   W("init.style0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELWIDTH, 0, 2);
   W("init.width0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 12.5);
   W("init.value0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 1, 25.0);
   W("init.value1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 2, 0x445566);
   W("init.color2", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, -1);
   W("init.levels_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("init.color0_after_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 12.5);
   W("init.value0_after_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 0);
   W("init.levels0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("init.color0_after_0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 12.5);
   W("init.value0_after_0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 1);
   W("init.levels1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 1, 0x112233);
   W("init.color1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 1, 12.5);
   W("init.value1_after_1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
}

void RunCalculate()
{
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 2);
   W("calc.levels2", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("calc.color0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 1, 0x445566);
   W("calc.color1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 2, 0x445566);
   W("calc.color2", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELSTYLE, 0, 2);
   W("calc.style0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELWIDTH, 0, 2);
   W("calc.width0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 12.5);
   W("calc.value0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 2, 12.5);
   W("calc.value2", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0x112233);
   W("calc.color_flat", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 1.5);
   W("calc.value_flat", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 0);
   W("calc.levels0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("calc.color0_after_0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 12.5);
   W("calc.value0_after_0", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, -1);
   W("calc.levels_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("calc.color0_after_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 0, 12.5);
   W("calc.value0_after_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 3);
   W("calc.levels3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 2, 0x010203);
   W("calc.color2_after_3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 2, 30.5);
   W("calc.value2_after_3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELSTYLE, 2, 99);
   W("calc.style_bad", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELWIDTH, 2, -1);
   W("calc.width_neg", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 3, 0x010203);
   W("calc.color3_after_3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetDouble(INDICATOR_LEVELVALUE, 3, 30.5);
   W("calc.value3_after_3", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELS, 1);
   W("calc.levels1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 0, 0x112233);
   W("calc.color0_after_1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
   {
   ResetLastError();
   bool ok = IndicatorSetInteger(INDICATOR_LEVELCOLOR, 1, 0x112233);
   W("calc.color1_after_1", "s=" + IntegerToString(ok ? 1 : 0) + ",e=" + IntegerToString(GetLastError()));
   }
}

int OnInit()
{
   SetIndexBuffer(0, Buf, INDICATOR_DATA);
   g_file = FileOpen("indicator_levels_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   RunInit();
   return INIT_SUCCEEDED;
}

int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[],
                const double &open[], const double &high[], const double &low[],
                const double &close[], const long &tick_volume[], const long &volume[],
                const int &spread[])
{
   if(g_file != INVALID_HANDLE && rates_total > 0)
   {
      RunCalculate();
      W("done", "1");
      FileClose(g_file);
      g_file = INVALID_HANDLE;
   }
   return rates_total;
}
