// Original DegenView oracle helper: attach the paired EMA indicator to the active chart and save
// a fixed-size chart-only PNG to MQL5/Files/paired_mt5.png.
#property strict

void OnStart()
{
    // Keep the chart clean: only the paired custom indicator remains in the main window.
    for(int i = ChartIndicatorsTotal(0, 0) - 1; i >= 0; i--)
    {
        string name = ChartIndicatorName(0, 0, i);
        if(name != "PairedEmas")
            ChartIndicatorDelete(0, 0, name);
    }
    int handle = iCustom(_Symbol, _Period, "PairedEmas", 12, 26, 50);
    if(handle != INVALID_HANDLE)
    {
        bool present = false;
        for(int i = 0; i < ChartIndicatorsTotal(0, 0); i++)
            if(ChartIndicatorName(0, 0, i) == "PairedEmas")
                present = true;
        if(!present)
            ChartIndicatorAdd(0, 0, handle);
    }
    ChartSetInteger(0, CHART_SCALE, 3);
    ChartSetInteger(0, CHART_SHIFT, false);
    ChartSetInteger(0, CHART_AUTOSCROLL, true);
    ChartNavigate(0, CHART_END, 0);
    ChartRedraw(0);
    Sleep(800);
    ResetLastError();
    bool saved = ChartScreenShot(0, "paired_mt5.png", 1200, 700, ALIGN_RIGHT);
    Print("paired screenshot: ", saved, " error=", GetLastError(), " symbol=", _Symbol, " period=", _Period);
}
