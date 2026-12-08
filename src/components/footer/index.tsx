export default function Footer() {
    return (
        <footer className="fixed bottom-2 right-4 z-30 bg-transparent text-[11px] font-medium text-base-content/65">
            <div className="flex items-center gap-2">
                <span>© {new Date().getFullYear()}</span>
                <span>•</span>
                <span className="font-semibold text-base-content/80">Stellaron SRTools</span>
            </div>
        </footer>
    )
}
