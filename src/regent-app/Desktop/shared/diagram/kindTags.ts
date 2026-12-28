// Every name of a diagram a model may write: as the "type" of a spec or as the
// tag of its block.
import { KIND_NAMES } from './kinds';

const FIRST = new Set([
  'flow', 'concept', 'cycle', 'timeline', 'compare', 'comparison', 'mindmap', 'pie', 'sequence', 'journey', 'quadrant', 'figure', 'geometry', 'state', 'statemachine', 'class', 'classdiagram', 'uml', 'bar', 'barchart', 'chart', 'line', 'linechart',
  'grid', 'table', 'punnett', 'truthtable', 'molecule', 'structure', 'fraction', 'fractions', 'numberline', 'steps', 'working', 'solution', 'layers', 'stack', 'pyramid', 'streams', 'sankey', 'tree', 'orgchart', 'familytree', 'venn', 'overlap',
  'balance', 'scales', 'proscons', 'radar', 'profile', 'iceberg', 'gauge', 'number', 'waffle', 'funnel', 'heatmap', 'heat', 'plan', 'gantt', 'schedule', 'globe', 'solid', 'model', 'surface', 'bars3d', 'scatter3d', 'molecule3d', 'orbits', 'helix',
]);
export const isKindName = (name: string): boolean => {
  const plain = name.toLowerCase().replace(/[\s_-]/g, '');
  return FIRST.has(plain) || KIND_NAMES.has(plain);
};
