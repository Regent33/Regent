// What models really write as Mermaid, read into Regent's own diagrams.
import { describe, expect, test } from 'bun:test';
import { fromMermaid } from '../fromMermaid';

describe('flow charts', () => {
  test('names, shapes, labels on arrows, chains and several at once', () => {
    const s = fromMermaid(`flowchart TD
    A[Start here] --> B{Is it raining?}
    B -->|Yes| C(Take an umbrella)
    B -- No --> D([Go out]) --> E((Done))
    C --> E
    C & D -.-> F["Look up -- it clears"]
    style A fill:#f9f`);
    expect(s).toMatchObject({ type: 'flow', nodes: [{ id: 'A', label: 'Start here' }, { id: 'B', label: 'Is it raining?' }, { id: 'C', label: 'Take an umbrella' }, { id: 'D', label: 'Go out' }, { id: 'E', label: 'Done' }, { id: 'F', label: 'Look up -- it clears' }] });
    expect(s?.type === 'flow' && s.edges).toEqual([{ from: 'A', to: 'B' }, { from: 'B', to: 'C', label: 'Yes' }, { from: 'B', to: 'D', label: 'No' }, { from: 'D', to: 'E' }, { from: 'C', to: 'E' }, { from: 'C', to: 'F' }, { from: 'D', to: 'F' }]);
  });
  test('on one line, and with groups around', () => {
    expect(fromMermaid('graph LR; A-->B; B-->C')).toMatchObject({ nodes: [{ id: 'A' }, { id: 'B' }, { id: 'C' }], edges: [{ from: 'A', to: 'B' }, { from: 'B', to: 'C' }] });
    expect(fromMermaid('graph TD\nsubgraph One\nA[x]-->B[y]\nend')).toMatchObject({ nodes: [{ label: 'x' }, { label: 'y' }] });
  });
});

test('a talk between people', () => {
  expect(fromMermaid('sequenceDiagram\n  participant B as Browser\n  B->>Server: GET /\n  activate Server\n  Server-->>B: 200 OK\n  Note over B: done')).toMatchObject({
    type: 'sequence', messages: [{ from: 'Browser', to: 'Server', text: 'GET /' }, { from: 'Server', to: 'Browser', text: '200 OK' }],
  });
});

test('pies, times and journeys, with their titles', () => {
  expect(fromMermaid('pie title Pets\n  "Dogs" : 386\n  "Cats" : 85.5')).toMatchObject({ type: 'pie', title: 'Pets', slices: [{ name: 'Dogs', value: 386 }, { name: 'Cats', value: 85.5 }] });
  expect(fromMermaid('timeline\n  title The web\n  1991 : First page\n       : First browser\n  2004 : Facebook : Google')).toMatchObject({ type: 'timeline', title: 'The web', steps: [{ label: '1991', detail: 'First page, First browser' }, { label: '2004', detail: 'Facebook, Google' }] });
  expect(fromMermaid('journey\n  title My day\n  section Work\n    Make tea: 5: Me\n    Do work: 1: Me, Cat')).toMatchObject({ type: 'journey', sections: [{ name: 'Work', steps: [{ label: 'Make tea', score: 5 }, { label: 'Do work', score: 1 }] }] });
});

test('mind maps; a deep one becomes a tree', () => {
  expect(fromMermaid('mindmap\n  root((Garden))\n    Tools\n      Spade\n    Plants\n      Tomato')).toMatchObject({ type: 'mindmap', title: 'Garden', branches: [{ label: 'Tools', children: ['Spade'] }, { label: 'Plants', children: ['Tomato'] }] });
  expect(fromMermaid('mindmap\n  A\n    B\n      C\n        D')).toMatchObject({ type: 'tree', title: 'A', root: { label: 'A', children: [{ label: 'B', children: [{ label: 'C', children: [{ label: 'D' }] }] }] } });
});

test('states begin where the star points and end at it', () => {
  expect(fromMermaid('stateDiagram-v2\n  Idle --> Busy : start\n  [*] --> Idle\n  Busy --> [*]')).toMatchObject({ type: 'state', states: [{ id: 'Idle' }, { id: 'Busy' }], transitions: [{ from: 'Idle', to: 'Busy', label: 'start' }], finals: ['Busy'] });
});

test('classes and tables', () => {
  expect(fromMermaid('classDiagram\n  Animal <|-- Dog\n  class Animal {\n    +String name\n    +speak() void\n  }\n  Dog : +fetch()')).toMatchObject({
    type: 'class', classes: [{ name: 'Animal', fields: ['String name'], methods: ['speak() void'] }, { name: 'Dog', methods: ['fetch()'] }], links: [{ from: 'Dog', to: 'Animal', kind: 'inherits' }],
  });
  expect(fromMermaid('erDiagram\n  CUSTOMER ||--o{ ORDER : places\n  ORDER {\n    int id\n    string date\n  }')).toMatchObject({ type: 'tables', tables: [{ name: 'CUSTOMER', fields: [] }, { name: 'ORDER', fields: ['id', 'date'] }], links: [{ from: 'CUSTOMER', to: 'ORDER', kind: '1:n' }] });
});

test('charts, quadrants and branches', () => {
  expect(fromMermaid('xychart-beta\n  title "Rain"\n  x-axis [Jan, Feb]\n  y-axis "mm" 0 --> 90\n  bar [80, 50]')).toMatchObject({ type: 'bar', title: 'Rain', unit: 'mm', bars: [{ name: 'Jan', value: 80 }, { name: 'Feb', value: 50 }] });
  expect(fromMermaid('quadrantChart\n  x-axis Slow --> Quick\n  y-axis Small --> Big\n  Door: [0.8, 0.9]')).toMatchObject({ type: 'quadrant', xAxis: ['Slow', 'Quick'], yAxis: ['Small', 'Big'], points: [{ label: 'Door', x: 0.8, y: 0.9 }] });
  expect(fromMermaid('gitGraph\n  commit id: "Start"\n  branch search\n  commit\n  checkout main\n  merge search')).toMatchObject({ type: 'git', commits: [{ branch: 'main', label: 'Start' }, { branch: 'search' }, { branch: 'main', merge: 'search' }] });
});

test('what it does not know is left to Mermaid, and nothing breaks it', () => {
  for (const code of ['', 'sankey-beta\nA,B,3', 'gantt\n  section A\n  x: 2024-01-01, 3d', 'hello world', '---\ntitle: x\n---\n', 'graph', 'mindmap', 'classDiagram\n class A {', 'flowchart TD\n A[(' ]) expect(() => fromMermaid(code)).not.toThrow();
  expect(fromMermaid('gantt\n  section A\n  x: 2024-01-01, 3d')).toBeNull();
});
