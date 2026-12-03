import { Children, Fragment, isValidElement, type ReactNode } from "react";

interface PageBlock { node: ReactNode; key: string }

export function pageBlocks(children: ReactNode, prefix = ""): PageBlock[] {
  return Children.toArray(children).flatMap((node, index) => {
    const key = prefix + (isValidElement(node) ? node.key ?? index : index);
    return isValidElement<{ children?: ReactNode }>(node) && node.type === Fragment
      ? pageBlocks(node.props.children, key + "/")
      : [{ node, key }];
  });
}
