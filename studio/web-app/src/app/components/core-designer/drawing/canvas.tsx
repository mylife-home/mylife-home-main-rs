import { useContext, forwardRef } from 'react';
import { styled } from '@mui/material/styles';

import StoreProvider from '../../lib/store-provider';
import { TabIdContext } from '../../lib/tab-panel';
import { ComponentMoveContext } from '../component-move';
import { Konva, Stage, StageProps } from './konva';
import { CanvasThemeContext } from './theme';
import { ViewInfoContext } from './view-info';

const FullStage = styled(Stage)({
  position: 'absolute',
  height: '100%',
  width: '100%',
});

const Canvas = forwardRef<Konva.Stage, StageProps>(({ children, ...props }, ref) => {
  const themeProps = useContext(CanvasThemeContext);
  const viewInfoProps = useContext(ViewInfoContext);
  const tabId = useContext(TabIdContext);
  const componentMoveProps = useContext(ComponentMoveContext);

  return (
    <FullStage {...props} ref={ref}>
      <StoreProvider>
        <CanvasThemeContext.Provider value={themeProps}>
          <ViewInfoContext.Provider value={viewInfoProps}>
            <TabIdContext.Provider value={tabId}>
              <ComponentMoveContext.Provider value={componentMoveProps}>
                {children}
              </ComponentMoveContext.Provider>
            </TabIdContext.Provider>
          </ViewInfoContext.Provider>
        </CanvasThemeContext.Provider>
      </StoreProvider>
    </FullStage>
  );
});

export default Canvas;
