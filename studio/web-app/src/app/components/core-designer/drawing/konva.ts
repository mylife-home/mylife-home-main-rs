import Konva from 'konva';
import { useStrictMode } from 'react-konva';

useStrictMode(true);

// Centers the labels vertically in their line
Konva.legacyTextRendering = true;

export * from 'react-konva';
export { Konva };