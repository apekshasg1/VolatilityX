import Plotly from "plotly.js-basic-dist-min";
import createPlotlyComponentModule from "react-plotly.js/factory";

// CJS/ESM interop: the factory may arrive as .default
const createPlotlyComponent = createPlotlyComponentModule.default ?? createPlotlyComponentModule;
const PlotlyPlot = createPlotlyComponent(Plotly);

const base = {
  margin: { l: 60, r: 20, t: 40, b: 50 },
  paper_bgcolor: "rgba(0,0,0,0)",
  plot_bgcolor: "rgba(0,0,0,0)",
  font: { color: "#cbd5e1" },
  xaxis: { gridcolor: "#243049" },
  yaxis: { gridcolor: "#243049" },
  legend: { orientation: "h", y: -0.2 },
};

export default function Plot({ data, layout }) {
  return (
    <PlotlyPlot
      data={data}
      layout={{ ...base, ...layout, xaxis: { ...base.xaxis, ...layout.xaxis }, yaxis: { ...base.yaxis, ...layout.yaxis } }}
      config={{ responsive: true, displaylogo: false }}
      useResizeHandler
      style={{ width: "100%", height: "360px" }}
    />
  );
}
