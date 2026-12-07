"use client";
import { createContext, PropsWithChildren } from "react";
import useLocaleStore from "@/stores/localeStore";

interface ThemeContextType {
    theme?: string;
}
export const ThemeContext = createContext<ThemeContextType>({});

export const ThemeProvider = ({ children }: PropsWithChildren) => {
    const theme = useLocaleStore((state) => state.theme);

    return (
        <ThemeContext.Provider value={{ theme }}>
            {children}
        </ThemeContext.Provider>
    );
};
