// Original MT5 oracle probe: conflicting chart-window and separate-window properties.
#property indicator_chart_window
#property indicator_separate_window
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
   return rates_total;
}
