import React, { useContext, forwardRef } from 'react';
import { makeStyles } from 'tss-react/mui';

import StoreProvider from '../../lib/store-provider';
import { TabIdContext } from '../../lib/tab-panel';
import { ComponentMoveContext } from '../component-move';
import { Konva, Stage, StageProps } from './konva';
import { CanvasThemeContext } from './theme';
import { ViewInfoContext } from './view-info';

const useStyles = makeStyles({ name: 'drawing-canvas' })((theme) => ({
  container: {
    position: 'absolute',
    height: '100%',
    width: '100%',
  }
}));

const Canvas = forwardRef<Konva.Stage, StageProps>(({ children, className, ...props }, ref) => {
  const themeProps = useContext(CanvasThemeContext);
  const viewInfoProps = useContext(ViewInfoContext);
  const tabId = useContext(TabIdContext);
  const componentMoveProps = useContext(ComponentMoveContext);
  const { classes, cx } = useStyles();

  return (
    <Stage {...props} ref={ref} className={cx(classes.container, className)}>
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
    </Stage>
  );
});

export default Canvas;
