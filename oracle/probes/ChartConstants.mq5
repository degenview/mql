// Original probe: chart/object constants added after the 2026-12-24 external indicator sweep.
#property strict
void Put(int file, string name, long value)
{
   FileWrite(file, name + "=" + IntegerToString(value));
}
void OnStart()
{
   int file = FileOpen("chart_constants.txt", FILE_WRITE | FILE_TXT | FILE_ANSI);
   if(file == INVALID_HANDLE)
      return;
   Put(file, "OBJPROP_FILL", OBJPROP_FILL);
   Put(file, "OBJ_ARROW_LEFT_PRICE", OBJ_ARROW_LEFT_PRICE);
   Put(file, "OBJ_ARROW_RIGHT_PRICE", OBJ_ARROW_RIGHT_PRICE);
   Put(file, "CHART_WINDOWS_TOTAL", CHART_WINDOWS_TOTAL);
   Put(file, "CHART_PRICE_MIN", CHART_PRICE_MIN);
   Put(file, "CHART_PRICE_MAX", CHART_PRICE_MAX);
   Put(file, "CHART_SHOW_BID_LINE", CHART_SHOW_BID_LINE);
   Put(file, "CHART_SHOW_ASK_LINE", CHART_SHOW_ASK_LINE);
   Put(file, "CHART_COLOR_BACKGROUND", CHART_COLOR_BACKGROUND);
   Put(file, "CHART_COLOR_FOREGROUND", CHART_COLOR_FOREGROUND);
   Put(file, "CHART_COLOR_GRID", CHART_COLOR_GRID);
   Put(file, "CHART_COLOR_CHART_UP", CHART_COLOR_CHART_UP);
   Put(file, "CHART_COLOR_CHART_DOWN", CHART_COLOR_CHART_DOWN);
   Put(file, "CHART_COLOR_CHART_LINE", CHART_COLOR_CHART_LINE);
   Put(file, "CHART_COLOR_CANDLE_BULL", CHART_COLOR_CANDLE_BULL);
   Put(file, "CHART_COLOR_CANDLE_BEAR", CHART_COLOR_CANDLE_BEAR);
   Put(file, "CHART_COLOR_STOP_LEVEL", CHART_COLOR_STOP_LEVEL);
   FileClose(file);
}
