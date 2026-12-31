// Original MT5 oracle probe: accepted indicator/global property directives.
#property indicator_chart_window
#property indicator_buffers 3
#property indicator_plots 2
#property indicator_type1 DRAW_LINE
#property indicator_color1 clrRed,clrBlue
#property indicator_width1 2
#property indicator_style1 STYLE_DOT
#property indicator_label1 "A;B"
#property indicator_minimum 0
#property indicator_maximum 100
#property indicator_height 120
#property indicator_applied_price PRICE_CLOSE
#property indicator_level1 10
#property indicator_levelcolor clrRed
#property indicator_levelstyle STYLE_DOT
#property indicator_levelwidth 2
#property version "1.0"
#property description "Probe"
#property copyright "Probe"
#property link "https://example.invalid"
#property stacksize 1024
#property library
#property strict
#property script_show_inputs
int OnCalculate(const int rates_total, const int prev_calculated, const datetime &time[], const double &open[], const double &high[], const double &low[], const double &close[], const long &tick_volume[], const long &volume[], const int &spread[])
{
   return rates_total;
}
