import { useContext, forwardRef } from 'react';
import { styled } from '@mui/material/styles';

import StoreProvider from '../../lib/store-provider';
import { TabIdContext } from '../../lib/tab-panel';
import { ComponentMoveContext } from '../component-move';
import { Konva, Stage, StageProps } from './konva';
import { CanvasThemeContext } from './theme';
import { DrawnAreaContext } from './view-info';

const FullStage = styled(Stage)({
  position: 'absolute',
  height: '100%',
  width: '100%',
});

const Canvas = forwardRef<Konva.Stage, StageProps>(({ children, ...props }, ref) => {
  const themeProps = useContext(CanvasThemeContext);
  const drawnArea = useContext(DrawnAreaContext);
  const tabId = useContext(TabIdContext);
  const componentMoveProps = useContext(ComponentMoveContext);

  return (
    <FullStage {...props} ref={ref}>
      <StoreProvider>
        <CanvasThemeContext.Provider value={themeProps}>
          <DrawnAreaContext.Provider value={drawnArea}>
            <TabIdContext.Provider value={tabId}>
              <ComponentMoveContext.Provider value={componentMoveProps}>
                {children}
              </ComponentMoveContext.Provider>
            </TabIdContext.Provider>
          </DrawnAreaContext.Provider>
        </CanvasThemeContext.Provider>
      </StoreProvider>
    </FullStage>
  );
});

export default Canvas;
