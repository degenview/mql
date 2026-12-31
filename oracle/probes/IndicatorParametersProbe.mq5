// Original MT5 oracle script: IndicatorParameters signature results on custom/built-in handles.
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void DumpParams(const string key, const int handle)
{
   ENUM_INDICATOR type = (ENUM_INDICATOR)12345;
   MqlParam params[];
   ResetLastError();
   int n = IndicatorParameters(handle, type, params);
   int e = GetLastError();
   W(key + ".head",
     "n=" + IntegerToString(n) + ",e=" + IntegerToString(e) +
     ",t=" + IntegerToString((int)type) + ",sz=" + ArraySize(params));
   for(int i = 0; i < ArraySize(params); i++)
   {
      W(key + ".p." + IntegerToString(i),
        "t=" + IntegerToString((int)params[i].type) +
        ",i=" + IntegerToString(params[i].integer_value) +
        ",d=" + DoubleToString(params[i].double_value, 8) +
        ",s=" + params[i].string_value);
   }
}

void DumpPreSized(const string key, const int handle, const int size)
{
   ENUM_INDICATOR type = (ENUM_INDICATOR)12345;
   MqlParam params[];
   ArrayResize(params, size);
   ResetLastError();
   int n = IndicatorParameters(handle, type, params);
   int e = GetLastError();
   W(key + ".head",
     "n=" + IntegerToString(n) + ",e=" + IntegerToString(e) +
     ",t=" + IntegerToString((int)type) + ",sz=" + ArraySize(params));
   for(int i = 0; i < ArraySize(params) && i < 12; i++)
   {
      W(key + ".p." + IntegerToString(i),
        "t=" + IntegerToString((int)params[i].type) +
        ",i=" + IntegerToString(params[i].integer_value) +
        ",d=" + DoubleToString(params[i].double_value, 8) +
        ",s=" + params[i].string_value);
   }
}

void OnStart()
{
   g_file = FileOpen("indicator_parameters_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;

   MqlParam def;
   W("default", "t=" + IntegerToString((int)def.type) +
     ",i=" + IntegerToString(def.integer_value) +
     ",d=" + DoubleToString(def.double_value, 8) +
     ",s=" + def.string_value);
   W("const.TYPE_INT", IntegerToString((int)TYPE_INT));
   W("const.TYPE_LONG", IntegerToString((int)TYPE_LONG));
   W("const.TYPE_DOUBLE", IntegerToString((int)TYPE_DOUBLE));
   W("const.TYPE_BOOL", IntegerToString((int)TYPE_BOOL));
   W("const.TYPE_STRING", IntegerToString((int)TYPE_STRING));
   W("const.TYPE_COLOR", IntegerToString((int)TYPE_COLOR));
   W("const.TYPE_DATETIME", IntegerToString((int)TYPE_DATETIME));
   W("const.TYPE_UINT", IntegerToString((int)TYPE_UINT));
   W("const.IND_CUSTOM", IntegerToString((int)IND_CUSTOM));
   W("const.IND_MA", IntegerToString((int)IND_MA));
   W("const.IND_RSI", IntegerToString((int)IND_RSI));

   int custom = iCustom(_Symbol, _Period, "IndicatorParamsTarget");
   W("custom.handle", "h=" + IntegerToString(custom) + ",e=" + IntegerToString(GetLastError()));
   DumpParams("custom", custom);

   DumpPreSized("presized0", custom, 0);
   DumpPreSized("presized3", custom, 3);
   DumpPreSized("presized20", custom, 20);

   int ma = iMA(_Symbol, _Period, 14, 0, MODE_SMA, PRICE_CLOSE);
   W("ma.handle", "h=" + IntegerToString(ma) + ",e=" + IntegerToString(GetLastError()));
   DumpParams("ma", ma);

   DumpParams("zero", 0);
   DumpParams("neg", -1);
   DumpParams("missing", 999999);

   IndicatorRelease(ma);
   DumpParams("released", ma);

   int h2 = iCustom(_Symbol, _Period, "MissingIndicatorXYZ");
   W("missingcustom.handle", "h=" + IntegerToString(h2) + ",e=" + IntegerToString(GetLastError()));
   DumpParams("missingcustom", h2);

   W("done", "1");
   FileClose(g_file);
}
