// Original MT5 oracle script: MqlParam layout sizes.
int g_file = INVALID_HANDLE;

void W(const string key, const string value)
{
   if(g_file != INVALID_HANDLE)
      FileWriteString(g_file, key + "=" + value + "\r\n");
}

void OnStart()
{
   g_file = FileOpen("mql_param_layout_probe.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(g_file == INVALID_HANDLE) return;
   MqlParam sample;
   W("sizes", "total=" + IntegerToString((int)sizeof(MqlParam)) +
     ",type=" + IntegerToString((int)sizeof(sample.type)) +
     ",integer=" + IntegerToString((int)sizeof(sample.integer_value)) +
     ",double=" + IntegerToString((int)sizeof(sample.double_value)) +
     ",string=" + IntegerToString((int)sizeof(sample.string_value)));
   W("done", "1");
   FileClose(g_file);
}
