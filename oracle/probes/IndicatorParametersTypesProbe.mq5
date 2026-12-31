// Original MT5 oracle script: remaining primitive input types and TYPE_* constants.
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void Dump(const string key, const int handle)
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
        ",d=" + DoubleToString(params[i].double_value, 8));
   }
}

void OnStart()
{
   g_file = FileOpen("indicator_parameters_types_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   W("const.TYPE_CHAR", IntegerToString((int)TYPE_CHAR));
   W("const.TYPE_UCHAR", IntegerToString((int)TYPE_UCHAR));
   W("const.TYPE_SHORT", IntegerToString((int)TYPE_SHORT));
   W("const.TYPE_USHORT", IntegerToString((int)TYPE_USHORT));
   W("const.TYPE_ULONG", IntegerToString((int)TYPE_ULONG));
   W("const.TYPE_FLOAT", IntegerToString((int)TYPE_FLOAT));
   int h = iCustom(_Symbol, _Period, "IndicatorParamsTypes");
   W("handle", "h=" + IntegerToString(h) + ",e=" + IntegerToString(GetLastError()));
   Dump("types", h);
   W("done", "1");
   FileClose(g_file);
}
